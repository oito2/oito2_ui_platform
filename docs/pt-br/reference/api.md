🌐 [English](../../en/reference/api.md) | **Português** | 🏠 [Índice](../index.md)

---

# API

A documentação completa, com todas as assinaturas, fica no docs.rs (`cargo doc --open` num clone). Esta página lista os itens públicos.

## `oito2_ui_core`

| Item | Tipo | Finalidade |
|---|---|---|
| `OperatingSystem` | enum | `Android`, `Fuchsia`, `Ios`, `Linux`, `Macos`, `Windows`; `current`, `as_str`, `from_name`, `ALL` |
| `Platform` | struct | `{ os, is_web }`; `new`, `current`, `is_desktop_native`, `is_touch`, `is_web_touch`, `uses_touch_input`, `is_linux`, `is_windows`, `is_macos`, `is_android`, `is_ios`, `input_density` |
| `InputDensity` | enum | `Pointer`, `Touch` |
| `Roundness` | enum | `Round`, `SlightlyRound`, `Square`; `as_str`, `from_name`, `ALL` |
| `Density` | enum | `Compact`, `Standard`, `Spacious`; `as_str`, `from_name`, `ALL` |
| `DesktopEnvironment` | enum | 10 desktops e `Unknown`; `detect`, `as_str`, `from_name`, `ALL` |
| `WindowButton` | enum | `Minimize`, `Maximize`, `Close`; `as_str` |
| `WindowButtonLayout` | struct | `{ leading, trailing }`; `new`, `parse_gnome`, `parse_kde`, `parse_xfwm`, `default_for`, `is_empty` |
| `WindowControlStyle` | enum | `Gnome`, `Breeze`, `Xfwm`, `Cosmic`, `Windows`, `Macos`, `None`; `resolve`, `as_str`, `from_name`, `ALL` |
| `DecorationMode` | enum | `Auto`, `ClientSide`, `ServerSide`; `resolve`, `as_str`, `from_name`, `ALL` |
| `Decoration` | enum | O que o `DecorationMode::resolve` devolve: `ClientSide`, `ServerSide`; `as_str` |
| `WindowFrame` | enum | `Native`, `Undecorated`, `GtkHeaderless`; `platform_default`, `as_str`, `FromStr`, `ALL` |
| `ParseWindowFrameError` | struct | Erro do `FromStr` de `WindowFrame`, com o `name` rejeitado |
| `window_menu` | módulo | `supported`, `validate_position`, `MAX_COORDINATE`, `InvalidPositionError` |
| `AccentColor` | enum | Os nove nomes da paleta do GNOME; `hex`, `as_str`, `from_name`, `ALL`, `FALLBACK` |
| `ColorScheme` | enum | `Light`, `Dark`; `from_portal`, `from_gnome_preference`, `as_str`, `from_name`, `ALL` |
| `RawSettings` | struct | Os valores que um leitor coletou; `gsetting_text`, `gsetting_flag` |
| `ConfigValues` | struct | Os valores dos arquivos de configuração do desktop |
| `SettingValue` | enum | Um valor GSettings: `Text(String)`, `Flag(bool)`, `Int(i64)` ou `Double(f64)`; o `RawSettings` os lê com `gsetting_text`, `gsetting_flag`, `gsetting_int` e `gsetting_double` |
| `raw::schemas`, `raw::files`, `raw::GSETTINGS_KEYS` | consts | Os schemas, chaves e arquivos que os leitores usam |
| `SystemSettings` | struct | `{ platform, desktop_environment, window_control_style, window_button_layout, accent_color, color_scheme, high_contrast, reduce_motion, text_scale_factor, cursor_size, roundness, density }`; `fallback`, `compose` |
| `Color` | struct | Uma cor sRGB com canais `f64`: `{ r, g, b, a }`; `rgb`, `from_rgb8`, `from_f32`, `from_hex`, `to_rgba8`, `to_f32`, `to_hex`, `BLACK`, `WHITE` |
| `contrast` | módulo | `luminance`, `ratio`, `min_ratio`, `foreground_for`, `ensure` |

## `oito2_ui_platform`

| Item | Tipo | Finalidade |
|---|---|---|
| `read_raw_settings()` | fn | Lê os armazenamentos da plataforma em execução para um `RawSettings` |
| `read_system_settings()` | fn | `read_raw_settings` composto para `Platform::current()` |
| `watch(on_change)` | fn (feature `watch`) | Inicia um `SettingsWatcher`, que informa as configurações atuais e depois cada mudança; `Error::Unsupported` fora do Linux, Windows e macOS |
| `SettingsWatcher` | struct (feature `watch`) | Informa as configurações até ser descartado; `Send + Sync` |
| `Error`, `Result` | enum, alias | `Unsupported(String)`, `Internal(String)` |
| `foundation` | reexport | O crate `oito2_ui_core` inteiro |
| `RawSettings`, `SystemSettings`, `Platform`, `ColorScheme`, `ConfigValues`, `SettingValue` | reexports | Do `oito2_ui_core` |

## Tipos não exaustivos

Estes tipos são `#[non_exhaustive]`, então uma versão futura pode acrescentar uma variante ou um campo sem quebrar o código que os usa:

- Enums: `OperatingSystem`, `DesktopEnvironment`, `WindowControlStyle`, `WindowFrame`, `AccentColor`, `SettingValue` e `oito2_ui_platform::Error`. Um `match` sobre eles fora do crate precisa de um braço `_`.
- Structs: `Platform`, `RawSettings`, `ConfigValues`, `SystemSettings`, `ParseWindowFrameError` e `InvalidPositionError`. Fora do crate eles não podem ser montados com literal de struct, nem com `..Default::default()`: comece de um construtor (`Platform::new`, `RawSettings::default()`, `ConfigValues::default()`, `SystemSettings::fallback`) e atribua os campos públicos.

```rust
use oito2_ui_core::{DesktopEnvironment, OperatingSystem, Platform, SystemSettings};

let mut settings = SystemSettings::fallback(
    Platform::new(OperatingSystem::Linux, false),
    Some(DesktopEnvironment::Kde),
);
settings.high_contrast = true;
```

`ColorScheme`, `InputDensity`, `Roundness`, `Density`, `DecorationMode`, `Decoration`, `Color`, `WindowButton` e `WindowButtonLayout` são conjuntos fechados e continuam exaustivos.

## Features

| Crate | Feature | Padrão | Efeito |
|---|---|---|---|
| `oito2_ui_core` | `serde` | sim | `Serialize`/`Deserialize` para todo tipo público, exceto `Color` |
| `oito2_ui_platform` | `serde` | sim | Ativa `oito2_ui_core/serde` e serializa o `Error` |
| `oito2_ui_platform` | `watch` | não | `watch`, `SettingsWatcher` |
