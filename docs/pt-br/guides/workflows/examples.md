🌐 [English](../../../en/guides/workflows/examples.md) | **Português** | 🏠 [Índice](../../index.md)

---

# Exemplos de integração

## Um plugin Tauri

Repasse os valores brutos para um webview, que os compõe com as regras TypeScript do `@oito2/ui-settings`:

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

O primeiro evento traz as configurações atuais e pode chegar antes de o webview escutar, então o webview ainda as pede uma vez com `read_settings`.

## Um loop de eventos

Qualquer loop de eventos pode receber as configurações por um canal; o callback roda numa thread do observador:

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

Num toolkit gráfico, troque o `recv` bloqueante pelo mecanismo de despertar do próprio toolkit (por exemplo um proxy do loop de eventos do winit, ou um canal assíncrono ligado a uma subscription do Iced).

## Compor JSON vindo de outro lugar

```rust
use oito2_ui_core::{Platform, RawSettings, SystemSettings};

fn main() -> Result<(), serde_json::Error> {
    let raw: RawSettings = serde_json::from_str(r#"{ "xdgCurrentDesktop": "KDE" }"#)?;
    let settings = SystemSettings::compose(&raw, Platform::current());
    println!("{settings:?}");
    Ok(())
}
```

Campos ausentes recebem os valores padrão, então o JSON de leitores mais antigos (sem `colorScheme`, `kdeLookAndFeelPackage` ou `cosmicIsDark`) continua sendo lido.

## Decorações da janela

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

## Contraste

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

Um toolkit que guarda os canais como `f32`, como o Iced, converte com `Color::from_f32` e `Color::to_f32`. Alargar cada canal à mão mantém o erro de arredondamento do `f32`, e o `ensure` pode então dar uma cor com um nível de diferença.
