#!/usr/bin/env bash
# Copyright (C) 2026  OITO2
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
# GNU General Public License for more details.
#
# You should have received a copy of the GNU General Public License
# along with this program.  If not, see <https://www.gnu.org/licenses/>.

# Copies the conformance vectors that the crates run from a release of the
# OITO2 UI specification.
#
# Usage: tools/sync-conformance.sh <oito2_ui checkout> <tag>
#
# Reads the files of the tag with `git show`, so the checkout may be on any
# branch. Writes the suites listed below to the tests/vectors/ of the crate
# that runs them, and index.json and source.json (the repository, tag and
# commit of the copies) to crates/oito2_ui_core/tests/vectors/.
set -euo pipefail

if [[ $# -ne 2 ]]; then
  echo "usage: $0 <oito2_ui checkout> <tag>" >&2
  exit 2
fi
product="$1"
tag="$2"
crates="$(cd "$(dirname "$0")/.." && pwd)/crates"
core="$crates/oito2_ui_core/tests/vectors"
platform="$crates/oito2_ui_platform/tests/vectors"

core_suites=(
  color/contrast-ensure
  color/contrast-ratio
  color/foreground-for
  platform/desktop-environment
  platform/platform-flags
  platform/system-settings-fallback
  window/button-layout-default
  window/button-layout-gnome
  window/button-layout-kde
  window/button-layout-xfwm
  window/control-style
)
platform_suites=(
  platform/system-settings
)

commit="$(git -C "$product" rev-parse --verify --quiet "refs/tags/$tag^{commit}")" || {
  echo "error: no tag $tag in $product" >&2
  exit 1
}

# copy <target folder> <file>
copy() {
  mkdir -p "$(dirname "$1/$2")"
  git -C "$product" show "$commit:conformance/$2" > "$1/$2"
}

copy "$core" index.json
for suite in "${core_suites[@]}"; do
  copy "$core" "$suite.json"
done
for suite in "${platform_suites[@]}"; do
  copy "$platform" "$suite.json"
done
cat > "$core/source.json" <<JSON
{
  "repository": "oito2/oito2_ui",
  "tag": "$tag",
  "commit": "$commit"
}
JSON
echo "copied $((${#core_suites[@]} + ${#platform_suites[@]})) suites of $tag ($commit)"
