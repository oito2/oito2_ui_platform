# Contributing to OITO2 UI Platform

🌐 **Language:** English · [Português](docs/pt-br/contribuindo.md)

Thanks for your interest in OITO2 UI Platform. This guide covers the development setup, the rules every change follows and how releases are made.

## Where Changes Start

The [OITO2 UI specification](https://github.com/oito2/oito2_ui/tree/main/spec) is the source of truth of every rule in `oito2_ui_core`. A new desktop, a new setting or a different fallback is changed there first, with its conformance vectors, and only then is ported here. Bugs in the Rust readers, watchers and API are fixed directly in this repository.

## Development Setup

- Rust through `rustup`: `rust-toolchain.toml` pins 1.99.0 with `rustfmt` and `clippy`. The MSRV is 1.90.
- Linux: `libglib2.0-dev` and `pkg-config` (or your distribution's equivalent), plus `dbus` for `dbus-run-session`.
- [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) for the license and advisory check.

```bash
git clone https://github.com/oito2/oito2_ui_platform.git
cd oito2_ui_platform
rustup toolchain install 1.90 --profile minimal
cargo install cargo-deny --locked
```

## Repository Layout

| Path | Content |
|---|---|
| `crates/oito2_ui_core/` | Pure types and rules; `tests/conformance.rs` and `tests/compose.rs`; the conformance vectors under `tests/vectors/` |
| `crates/oito2_ui_platform/` | Platform readers (`src/linux/`, `src/windows/`, `src/macos/`), the watcher (`src/watcher.rs`), `examples/print_settings.rs` |
| `tools/` | `sync-conformance.sh`, which copies the conformance vectors |
| `.github/workflows/` | `ci.yml`, `conformance.yml`, `release.yml` |
| `deny.toml` | Accepted licenses, ignored advisories and allowed sources |
| `docs/` | This documentation, in English (`en/`) and Portuguese (`pt-br/`) |

## Checks

Run all of them before opening a pull request; CI runs the same ones on Linux, Windows and macOS.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
cargo deny check
dbus-run-session -- cargo test --workspace --all-features --locked   # Linux; plain `cargo test` elsewhere
cargo test --workspace --no-default-features --locked
cargo +1.90 check --workspace --all-targets --all-features --locked
```

## Code Rules

- **License header.** Every hand-written `.rs` file starts with the GPL-3.0 header used in `crates/*/src/lib.rs` ("Copyright (C) 2026  OITO2").
- **Comments in English**, describing what the code does.
- **Documentation.** Every public item has rustdoc (`#![deny(missing_docs)]`).
- **Lints.** `unsafe_code` is forbidden in the workspace; clippy `unwrap_used`, `panic` and `todo` are denied (relaxed in tests by `clippy.toml`). `oito2_ui_platform` declares the same lints with `unsafe_code = "deny"`, and only `src/macos/watch.rs` allows unsafe code, each block with a `// SAFETY:` comment.
- **JSON contract.** The `serde` output stays identical to what the oito2_ui_svelte plugins send. New fields are optional and additive; every type with a `serde` contract has a serialization test.
- **Linux stores** go through GIO (`gio`/`glib` 0.18, the line of the `gtk` crate Tauri uses) and the settings portal over `gio::DBusConnection`: no `gsettings` subprocess and no `zbus`.

## Conformance Vectors

`crates/*/tests/vectors/` hold a copy of the vectors of one release of the specification, named in `crates/oito2_ui_core/tests/vectors/source.json`; never edit them by hand. To move to another release, run the script with a clone of [oito2_ui](https://github.com/oito2/oito2_ui) and the tag, port the changes and run the checks:

```bash
tools/sync-conformance.sh ../oito2_ui v0.10.0
```

See [Conformance](docs/en/architecture/conformance.md) for the suites and the workflow.

## Manual Tests

CI can't change a desktop's theme, so the readers and watchers are also checked by hand. Run:

```bash
cargo run -p oito2_ui_platform --example print_settings --features watch
```

| OS | Change while the example runs | Expected |
|---|---|---|
| Linux (GNOME family) | Window buttons layout, accent, light/dark style, high contrast | One `--- changed ---` block per change, with the new values |
| Linux (KDE, Xfce, COSMIC) | Title bar buttons, accent, color scheme | Same |
| Windows | Accent color, app mode (light/dark), contrast theme | Same |
| macOS | Accent, appearance, "Increase contrast" | The example prints the current values; changes are delivered only inside an app that runs the main run loop (see [How OITO2 UI Platform works](docs/en/concepts/how-oito2_ui_platform-works.md)) |

## Pull Requests

- One topic per pull request, with tests for the behavior it changes.
- Update the crate's `CHANGELOG.md` under `[Unreleased]` for user-visible changes, and the documentation in English and Portuguese.
- Fill in the pull request template.
- Code is contributed under GPL-3.0-or-later ([LICENSE](LICENSE)) and documentation under CC BY-SA 4.0 ([LICENSE-DOCS](LICENSE-DOCS)).

Report a security problem privately, as the [Security Policy](SECURITY.md) describes, never in an issue or pull request.

## Releases

Both crates share the workspace version (`[workspace.package] version` in `Cargo.toml`). While a version is in pre-release (`X.Y.Z-alpha.N`), `oito2_ui_platform` depends on the exact `oito2_ui_core` version. Only repository administrators can create, move or delete `v*` tags, and a published release is immutable: neither its files nor its tag can change, so a bad release is fixed with a new version.

1. Set the new version in `Cargo.toml` (`[workspace.package]` and the `oito2_ui_core` entry of `[workspace.dependencies]`), run `cargo check --workspace` to update `Cargo.lock`, change the version in the READMEs and `docs/`, move each `CHANGELOG.md` `[Unreleased]` section to the version with its date, and commit to `main`.
2. Tag the commit and push the tag:

   ```bash
   git tag -a vX.Y.Z -m "Release X.Y.Z"
   git push origin vX.Y.Z
   ```

3. The **Release** workflow checks that the tag equals the workspace version and that its commit is on `main`, publishes to crates.io, through trusted publishing, the crates whose version isn't there yet, once a maintainer approves the `release` environment, and drafts a GitHub Release with the changelog sections, marked as a pre-release for an `X.Y.Z-alpha.N` version. Publish the draft after reviewing it.

Trusted publishing can only be configured for a crate that already exists on crates.io, so the first version of a new crate is published by hand, before its tag is pushed:

1. Create a short-lived crates.io API token with the `publish-new` and `publish-update` scopes and run `cargo login`.
2. Publish in dependency order, from the release commit:

   ```bash
   cargo publish -p oito2_ui_core --locked
   cargo publish -p oito2_ui_platform --locked
   ```

3. Revoke the token. On each crate's crates.io page, add a trusted publisher (*Settings → Trusted Publishing*): owner `oito2`, repository `oito2_ui_platform`, workflow `release.yml`, environment `release`. The GitHub repository needs a `release` environment.
4. Push the tag as in step 2 above: the workflow finds the version already published, skips it and drafts the release.
