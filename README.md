<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/github-header-dark.svg">
  <img alt="OITO2 UI Platform by OITO2 Labs — Platform rules shared by the oito2 user interfaces, in Rust" src="docs/img/github-header-light.svg" width="100%">
</picture>

# OITO2 UI Platform

Rust crates with the platform rules shared by the oito2 user interfaces: desktop environment detection, window button layout and the system settings (accent color, high contrast, light or dark scheme) of Linux, Windows and macOS, read and watched live.

[![CI](https://github.com/oito2/oito2_ui_platform/actions/workflows/ci.yml/badge.svg)](https://github.com/oito2/oito2_ui_platform/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-1.90%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/github/license/oito2/oito2_ui_platform?label=license)](LICENSE)

🌐 **Language:** English · [Português](docs/pt-br/leiame.md)

## Table of Contents

- [Overview](#overview)
- [Prerequisites & Quick Installation](#prerequisites--quick-installation)
- [Documentation](#documentation)
- [License](#license)

## Overview

oito2 apps are written in Dart + Flutter ([oito2_ui_flutter](https://github.com/oito2/oito2_ui_flutter)) and in Rust: Tauri v2 apps with [oito2_ui_svelte](https://github.com/oito2/oito2_ui_svelte) and native apps with oito2_ui_iced. This workspace holds the platform logic the Rust side shares, so the Tauri plugins and the native app follow the system the same way the Flutter packages do. The design system, [oito2_ui](https://github.com/oito2/oito2_ui), is the source of truth of the rules.

Two crates, released together with one version:

| Crate | What it holds |
|---|---|
| [`oito2_ui_core`](crates/oito2_ui_core/README.md) | Pure types and rules, no I/O: `Platform`, `DesktopEnvironment`, `WindowButtonLayout`, `WindowControlStyle`, `DecorationMode`, `AccentColor`, `Color`, `contrast`, `ColorScheme`, `RawSettings` and `SystemSettings` with `fallback` and `compose`. |
| [`oito2_ui_platform`](crates/oito2_ui_platform/README.md) | Readers and watchers of the system stores: GSettings, configuration files and the settings portal on Linux, the Windows Runtime on Windows, AppKit on macOS. |

Main features:

- **Desktop detection** — GNOME, KDE Plasma, Xfce, Budgie, COSMIC, Cinnamon, MATE, LXQt, Pantheon and Unity, from `XDG_CURRENT_DESKTOP` and `DESKTOP_SESSION`.
- **Window controls** — the button layout of each desktop (`button-layout`, `kwinrc`, `xfwm4.xml`, COSMIC flags), the style to draw them in and whether the app or the system draws the title bar.
- **System settings** — accent color, high contrast, light or dark scheme, reduced motion, text scale and cursor size, plus the corner roundness and density of COSMIC, with the per-desktop fallbacks of OITO2 UI.
- **Color contrast** — the contrast ratio of two colors, the text color for a background and the adjustment of a color until it reaches a ratio.
- **Live changes** — `watch` reports the current settings and every change from a background thread, with no main loop required on Linux.
- **Same JSON as the plugins** — `serde` output identical to what the oito2_ui_svelte Tauri plugins send to their webview.

## Prerequisites & Quick Installation

| OS | Status | Minimum version | Runtime dependencies |
|---|---|---|---|
| Linux | Supported | Any distribution with GLib 2.56+ | `libglib2.0-0` (GIO); a D-Bus session bus and `xdg-desktop-portal` for the portal values |
| Windows | Supported | Windows 10 | — |
| macOS | Supported | macOS 10.14 | — |

Requirements to build:

- **Rust 1.90** or later (`rustup` installs the pinned 1.99.0 toolchain inside this repository).
- **Linux only:** the GLib development files and `pkg-config`.

```bash
# Debian / Ubuntu
sudo apt install libglib2.0-dev pkg-config
# Fedora
sudo dnf install glib2-devel pkgconf-pkg-config
```

Add the crates to a project:

```bash
cargo add oito2_ui_platform@=0.8.0-alpha.1 --features watch   # readers, watcher and the re-exported foundation
cargo add oito2_ui_core@=0.8.0-alpha.1                       # only the pure rules, no system dependency
```

Or try them from a clone:

```bash
git clone https://github.com/oito2/oito2_ui_platform.git
cd oito2_ui_platform
cargo run -p oito2_ui_platform --example print_settings --features watch
```

See [Installation](docs/en/getting-started/installation.md) for every option.

## Documentation

- [Documentation index](docs/en/index.md)
- [Quickstart](docs/en/getting-started/quickstart.md)
- [How OITO2 UI Platform works](docs/en/concepts/how-oito2_ui_platform-works.md)
- [Migrating from `oito2_foundation` and `oito2_settings`](docs/en/guides/migration.md)
- [API reference](docs/en/reference/api.md) and the full API on docs.rs
- [Contributing](CONTRIBUTING.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Security Policy](SECURITY.md)

## License

Code: GPL-3.0 — see [LICENSE](LICENSE). Documentation: CC BY-SA 4.0 — see [LICENSE-DOCS](LICENSE-DOCS).
