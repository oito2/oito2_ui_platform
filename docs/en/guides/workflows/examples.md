🌐 [Português](../../../pt-br/guides/workflows/examples.md) | **English** | 🏠 [Index](../../index.md)

---

# Integration Examples

## A Tauri Plugin

Forward the raw values to a webview, which composes them with the TypeScript rules of `@oito2/ui-settings`:

```rust,ignore
use tauri::{Emitter, Manager, Runtime, plugin::{Builder, TauriPlugin}};

#[tauri::command]
async fn read_settings() -> oito2_ui_platform::RawSettings {
    tauri::async_runtime::spawn_blocking(oito2_ui_platform::read_raw_settings)
        .await
        .unwrap_or_default()
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("oito2-settings")
        .invoke_handler(tauri::generate_handler![read_settings])
        .setup(|app, _api| {
            let handle = app.clone();
            let watcher = oito2_ui_platform::watch(move |raw| {
                let _ = handle.emit("oito2-settings://changed", raw);
            })?;
            // The watcher reports while the app holds it.
            app.manage(watcher);
            Ok(())
        })
        .build()
}
```

The first event carries the current settings and may come before the webview listens, so the webview still asks for them once with `read_settings`.

## An Event Loop

Any event loop can receive the settings through a channel; the callback runs on a watcher thread:

```rust,no_run
use std::sync::mpsc;
use oito2_ui_platform::{Platform, SystemSettings};

fn main() -> Result<(), oito2_ui_platform::Error> {
    let (sender, receiver) = mpsc::channel();
    let _watcher = oito2_ui_platform::watch(move |raw| {
        let _ = sender.send(SystemSettings::compose(raw, Platform::current()));
    })?;

    // In the loop: apply the current value, then every new one.
    while let Ok(settings) = receiver.recv() {
        println!("apply {:?}", settings.color_scheme);
    }
    Ok(())
}
```

In a GUI toolkit, replace the blocking `recv` with the toolkit's own wake-up mechanism (for example a winit event loop proxy, or an async channel bridged into an Iced subscription).

## Compose JSON Received from Elsewhere

```rust
use oito2_ui_core::{Platform, RawSettings, SystemSettings};

fn main() -> Result<(), serde_json::Error> {
    let raw: RawSettings = serde_json::from_str(r#"{ "xdgCurrentDesktop": "KDE" }"#)?;
    let settings = SystemSettings::compose(&raw, Platform::current());
    println!("{settings:?}");
    Ok(())
}
```

Missing fields take their defaults, so JSON from older readers (without `colorScheme`, `kdeLookAndFeelPackage` or `cosmicIsDark`) still loads.

## Window Decorations

```rust
use oito2_ui_core::{DecorationMode, Platform, SystemSettings, WindowFrame, window_menu};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Who draws the title bar: the app or the system, by the desktop.
    let settings = SystemSettings::fallback(Platform::current(), None);
    let decoration = DecorationMode::Auto.resolve(settings.platform, settings.desktop_environment);
    // How a Tauri window is framed.
    let frame: WindowFrame = "gtk-headerless".parse()?;
    let default = WindowFrame::platform_default(); // gtk-headerless on Linux, native on macOS, undecorated elsewhere
    let (x, y) = window_menu::validate_position(120.0, 18.0)?;
    let show_menu = window_menu::supported(); // Linux and Windows
    println!("{decoration} {frame} {default} ({x}, {y}) {show_menu}");
    Ok(())
}
```

## Contrast

```rust
use oito2_ui_core::{Color, contrast};

fn main() {
    let accent = Color::from_rgb8(0x00, 0x8C, 0xFF);
    // Darkened until white text on it reaches 4.5:1.
    let fill = contrast::ensure(accent, &[Color::WHITE], 4.5);
    println!("{fill} {:.2}", contrast::ratio(fill, Color::WHITE));
    // Black or white, whichever reads better on the accent.
    println!("{}", contrast::foreground_for(accent));
}
```

A toolkit that stores its channels as `f32`, such as Iced, converts with `Color::from_f32` and `Color::to_f32`. Widening each channel by hand keeps the rounding error of the `f32`, and `ensure` can then give a color one level off.
