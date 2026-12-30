🌐 [Português](../../pt-br/guides/migration.md) | **English** | 🏠 [Index](../index.md)

---

# Migrating from `oito2_foundation` and `oito2_settings`

`oito2_ui_core` replaces `oito2_foundation`, and `oito2_ui_platform` replaces `oito2_settings`. The old crates stop at 0.2.0; the new ones start at 0.8.0-alpha.1, and their minor version is the one of the [OITO2 UI](https://github.com/oito2/oito2_ui) specification they implement. This guide starts from 0.2.0; from 0.1.x, read [the last section](#coming-from-01x) too.

## 1. Replace the Dependencies

| Before | Now |
|---|---|
| `oito2_foundation` | `oito2_ui_core` |
| `oito2_settings` | `oito2_ui_platform` |

```toml
[dependencies]
oito2_ui_platform = { version = "=0.10.0-alpha.1", features = ["watch"] }
```

- Pin the exact version with `=`: Cargo treats one alpha as compatible with the next, but the API may change between them.
- The features keep their names (`serde`, on by default, and `watch`).
- The `serde` feature needs `serde` 1.0.230 or later. If `Cargo.lock` holds an older one, run `cargo update -p serde`.
- The license is GPL-3.0-or-later; it was GPL-3.0-only.

Then replace the paths: `oito2_foundation::` becomes `oito2_ui_core::`, and `oito2_settings::` becomes `oito2_ui_platform::`. The pure crate is still re-exported as `oito2_ui_platform::foundation`.

## 2. Rename the Types

Two names now belong to other types, so rename them before anything else:

| Before | Now | The old name is now |
|---|---|---|
| `Density` (`Pointer`, `Touch`) | `InputDensity` | `Density` (`Compact`, `Standard`, `Spacious`): the density of the interface |
| `Platform::density` | `Platform::input_density` | — |
| `DecorationMode` (`Native`, `Undecorated`, `GtkHeaderless`) | `WindowFrame` | `DecorationMode` (`Auto`, `ClientSide`, `ServerSide`): who draws the title bar |
| `ParseDecorationModeError` | `ParseWindowFrameError` | — |

The JSON names of `InputDensity` and `WindowFrame` are the ones the old types had. The message of `ParseWindowFrameError` starts with "window frame".

## 3. Drop the First Read Around `watch`

`watch` used to report only the changes. Now it also calls the callback once when it starts, with the current settings, so an app doesn't read them before:

```rust,no_run
use oito2_ui_platform::{Platform, SystemSettings};

fn main() -> Result<(), oito2_ui_platform::Error> {
    let apply = |settings: SystemSettings| println!("{settings:?}");
    let watcher = oito2_ui_platform::watch(move |raw| {
        apply(SystemSettings::compose(raw, Platform::current()));
    });
    // Without a watcher there is no first callback: read once.
    let _watcher = match watcher {
        Ok(watcher) => Some(watcher),
        Err(_) => {
            apply(oito2_ui_platform::read_system_settings());
            None
        }
    };
    std::thread::park();
    Ok(())
}
```

- `watch` returns without waiting for that first reading, so it doesn't need a thread of its own to keep an interface responsive.
- A listener that connects later, such as a webview, can miss the first callback and still asks for the settings once.

## 4. Check the Values That Changed

- **`reduce_motion`** is `None` instead of `Some(false)` on Windows and macOS when the user doesn't ask for reduced motion, and `Some(false)` instead of `None` on touch systems and the web when nothing is reported. Compare with `Some(true)`, or use `unwrap_or(false)`.
- **`SystemSettings`** gains `roundness` and `density`, read from COSMIC and `None` elsewhere.
- **`RawSettings`** gains `toolkit_accent`, which the readers leave `None`: an app with a toolkit theme sets it before `compose`. `ConfigValues` gains `cosmic_radius_m` and `cosmic_interface_density`.
- **JSON** gains the matching optional fields: `roundness`, `density`, `toolkitAccent`, `cosmicRadiusM` and `cosmicInterfaceDensity`. JSON without them still loads.

## 5. Use What Is New

- `DecorationMode::Auto.resolve(platform, desktop)` tells whether the app or the system draws the title bar.
- The `contrast` module gives the contrast ratio of two colors, black or white text for a background, and a color adjusted until it reaches a ratio.
- `Color::from_f32` and `Color::to_f32` convert the colors of toolkits that store `f32` channels.

See the [integration examples](workflows/examples.md) and the [API reference](../reference/api.md).

## Coming from 0.1.x

0.2.0 made these changes, which also apply:

- Most enums and structs are `#[non_exhaustive]`: a `match` needs a `_` arm, and a struct is built with its constructor and has its fields set afterwards. See [Non-exhaustive types](../reference/api.md#non-exhaustive-types).
- `SystemSettings`, `RawSettings` and `SettingValue` no longer implement `Eq`, only `PartialEq`.
- `SettingValue` gains `Int` and `Double`, and `SystemSettings` gains `reduce_motion`, `text_scale_factor` and `cursor_size`.
- On Linux the portal's accent wins over the desktop's own, and the GNOME accent key is read on GNOME alone.

The changelogs list everything: [`oito2_ui_core`](../../../crates/oito2_ui_core/CHANGELOG.md) and [`oito2_ui_platform`](../../../crates/oito2_ui_platform/CHANGELOG.md).
