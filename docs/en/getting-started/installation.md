🌐 [Português](../../pt-br/getting-started/installation.md) | **English** | 🏠 [Index](../index.md)

---

# Installation

## Requirements

| OS | Status | Minimum version | Runtime dependencies |
|---|---|---|---|
| Linux | Supported | Any distribution with GLib 2.56+ | `libglib2.0-0` (GIO); a D-Bus session bus and `xdg-desktop-portal` for the portal values |
| Windows | Supported | Windows 10 | — |
| macOS | Supported | macOS 10.14 | — |

- **Rust 1.90** or later. Inside a clone, `rustup` installs the 1.99.0 toolchain pinned in `rust-toolchain.toml`.
- **`oito2_ui_core`** needs nothing else on any system.
- **`oito2_ui_platform` on Linux** links GLib and GIO through `pkg-config`, so building needs their development files.

### Linux build dependencies

| Distribution | Command |
|---|---|
| Debian, Ubuntu | `sudo apt install libglib2.0-dev pkg-config` |
| Fedora | `sudo dnf install glib2-devel pkgconf-pkg-config` |

Windows and macOS need no system package.

## Adding the Crates

```bash
# Readers, watcher and the re-exported foundation (oito2_ui_platform::foundation)
cargo add oito2_ui_platform@=0.10.0-alpha.1 --features watch

# Only the pure rules
cargo add oito2_ui_core@=0.10.0-alpha.1
```

Or in `Cargo.toml`:

```toml
[dependencies]
oito2_ui_platform = { version = "=0.10.0-alpha.1", features = ["watch"] }
```

0.10.0 is in pre-release: the API may still change from one alpha to the next, so pin the exact version with `=`. Until 1.0.0 the minor version is the one of the [OITO2 UI](https://github.com/oito2/oito2_ui) specification the crates implement.

These crates replace `oito2_foundation` (now `oito2_ui_core`) and `oito2_settings` (now `oito2_ui_platform`), published up to 0.2.0: see [Migration](../guides/migration.md).

### Features

| Crate | Feature | Default | Effect |
|---|---|---|---|
| `oito2_ui_core` | `serde` | yes | JSON (de)serialization of the settings types (`Color` has none) |
| `oito2_ui_platform` | `serde` | yes | JSON (de)serialization; enables `oito2_ui_core/serde` |
| `oito2_ui_platform` | `watch` | no | `watch` and `SettingsWatcher` |

### From Git

To follow the repository instead of a release:

```toml
[dependencies]
oito2_ui_platform = { git = "https://github.com/oito2/oito2_ui_platform", features = ["watch"] }
```

## Building from Source

```bash
git clone https://github.com/oito2/oito2_ui_platform.git
cd oito2_ui_platform
cargo build --workspace --all-features
cargo run -p oito2_ui_platform --example print_settings --features watch
```

The example prints the raw values and the composed settings of the machine, then each change until you press Ctrl+C. On macOS it prints only the current values: changes are delivered through an application's main run loop, which a command-line example doesn't run.

## Uninstalling

The crates install nothing on the system: remove them from `Cargo.toml` (`cargo remove oito2_ui_platform`).
