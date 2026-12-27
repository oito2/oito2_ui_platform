![OITO2 UI Platform by OITO2 Labs — Platform rules shared by the oito2 user interfaces, in Rust](https://raw.githubusercontent.com/oito2/oito2_ui_platform/main/docs/img/github-header-light.png)

# oito2_ui_core

Pure platform rules shared by the oito2 user interfaces: desktop environment detection, window button layout, window control style, window decoration, the composition of system settings and color contrast. No I/O and no system dependency.

Part of [OITO2 UI Platform](https://github.com/oito2/oito2_ui_platform). It implements the platform, window and contrast rules of the [OITO2 UI specification](https://github.com/oito2/oito2_ui/tree/main/spec) 0.8 and is tested against its conformance vectors. This crate replaces `oito2_foundation`: see the [migration guide](https://github.com/oito2/oito2_ui_platform/blob/main/docs/en/guides/migration.md).

## Usage

```toml
[dependencies]
oito2_ui_core = "=0.8.0-alpha.1"
```

```rust
use oito2_ui_core::{
    DesktopEnvironment, OperatingSystem, Platform, RawSettings, SystemSettings, WindowButtonLayout,
    WindowControlStyle,
};

let desktop = DesktopEnvironment::detect(Some("ubuntu:GNOME"), None);
assert_eq!(desktop, DesktopEnvironment::Gnome);

let layout = WindowButtonLayout::parse_gnome("close,minimize:");
assert!(layout.trailing.is_empty());

// Settings from the platform alone, or composed from what a reader collected.
let linux = Platform::new(OperatingSystem::Linux, false);
let fallback = SystemSettings::fallback(linux, Some(desktop));
assert_eq!(fallback.window_control_style, WindowControlStyle::Gnome);
let mut raw = RawSettings::default();
raw.xdg_current_desktop = Some("KDE".into());
let settings = SystemSettings::compose(&raw, linux);
assert_eq!(settings.desktop_environment, Some(DesktopEnvironment::Kde));
```

`RawSettings` is filled by [`oito2_ui_platform`](https://crates.io/crates/oito2_ui_platform), or by any reader that produces the same values (for example the JSON a Tauri plugin sends).

## Features

| Feature | Default | Effect |
|---|---|---|
| `serde` | yes | `Serialize`/`Deserialize` for every public type except `Color`, with the JSON names of the oito2 Tauri plugins |

## Design Note

In the Dart and TypeScript mirrors the composition lives in the settings package. Here `RawSettings` and `SystemSettings::compose` live in this pure crate, so applications and tests can compose settings without linking GIO.

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).
