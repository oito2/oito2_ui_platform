![OITO2 UI Platform by OITO2 Labs — Platform rules shared by the oito2 user interfaces, in Rust](https://raw.githubusercontent.com/oito2/oito2_ui_platform/main/docs/img/github-header-light.png)

# oito2_ui_platform

Reads and watches the desktop settings the oito2 user interfaces follow: window button layout, accent color, high contrast, light or dark scheme, reduced motion, text scale, cursor size, corner roundness and density, on Linux, Windows and macOS.

Part of [OITO2 UI Platform](https://github.com/oito2/oito2_ui_platform). The values are composed with the rules of [`oito2_ui_core`](https://crates.io/crates/oito2_ui_core), re-exported as `oito2_ui_platform::foundation`. This crate replaces `oito2_settings`: see the [migration guide](https://github.com/oito2/oito2_ui_platform/blob/main/docs/en/guides/migration.md).

## Usage

```toml
[dependencies]
oito2_ui_platform = { version = "=0.8.0-alpha.1", features = ["watch"] }
```

```rust,no_run
use oito2_ui_platform::{Platform, SystemSettings};

fn main() -> Result<(), oito2_ui_platform::Error> {
    // One read: the composed settings of the running platform.
    let settings = oito2_ui_platform::read_system_settings();
    println!("{:?} {:?}", settings.desktop_environment, settings.color_scheme);

    // The current settings and every change, from a background thread, until the watcher is dropped.
    let _watcher = oito2_ui_platform::watch(|raw| {
        let settings = SystemSettings::compose(raw, Platform::current());
        println!("{settings:?}");
    })?;
    std::thread::park();
    Ok(())
}
```

## Platforms

| OS | Read from | Watched through |
|---|---|---|
| Linux | GSettings, `kwinrc`/`kdeglobals`/`kcmfonts`/`kcminputrc`, `xfwm4.xml`/`xsettings.xml`, COSMIC and LXQt settings files, the `org.freedesktop.appearance` portal keys | GSettings signals, file monitors and the portal's `SettingChanged`, on a GLib main context of the watcher's own thread |
| Windows | `UISettings` (accent, background color, animations, text size) and `AccessibilitySettings` (high contrast) | `ColorValuesChanged`, `TextScaleFactorChanged`, `AnimationsEnabledChanged` and `HighContrastChanged` events |
| macOS | `NSColor.controlAccentColor`, "Increase contrast", "Reduce motion", the `AppleInterfaceStyle` user default | Notifications delivered through the application's main run loop |

Building on Linux needs the GLib development files (`libglib2.0-dev` on Debian/Ubuntu, `glib2-devel` on Fedora) and `pkg-config`. Inside a Flatpak sandbox only the portal values are available.

## Features

| Feature | Default | Effect |
|---|---|---|
| `serde` | yes | JSON (de)serialization with the names of the oito2 Tauri plugins |
| `watch` | no | `watch` and `SettingsWatcher` |

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).
