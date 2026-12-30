# Changelog

All notable changes to `oito2_ui_core` are documented in this file. Up to 0.2.0 the crate was published as `oito2_foundation`; those sections keep the names of their time.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.10.0-alpha.1] - 2026-12-30

### Changed

- Implements the platform, window and contrast rules of the OITO2 UI specification 0.10, which are the ones of 0.9: the API and the behavior don't change. While 0.10.0 is in pre-release the API may change between alphas, so pin the exact version.

## [0.9.0-alpha.1] - 2026-12-28

### Changed

- `compose` gives `reduce_motion` as `Some(false)` instead of `None` on touch systems and the web when `system_reduce_motion` is `None`. Linux, Windows and macOS apps are not affected.
- Implements the platform, window and contrast rules of the OITO2 UI specification 0.9, whose vectors for these rules are the ones of 0.8. While 0.9.0 is in pre-release the API may change between alphas, so pin the exact version.

## [0.8.0-alpha.1] - 2026-12-27

### Added

- `DecorationMode` (`Auto`, `ClientSide`, `ServerSide`) and `DecorationMode::resolve`, which gives the `Decoration` (`ClientSide` or `ServerSide`) of a window by platform and Linux desktop.
- `Color` and the module `contrast`: `luminance`, `ratio`, `min_ratio`, `foreground_for` and `ensure`. `Color::from_f32` and `Color::to_f32` convert the colors of toolkits that store `f32` channels.
- `RawSettings::toolkit_accent`, serialized as `toolkitAccent`: the accent of the app's toolkit theme, set by the app. On Linux `compose` uses it when the portal and the desktop give no accent.
- `Roundness` (`Round`, `SlightlyRound`, `Square`) and `Density` (`Compact`, `Standard`, `Spacious`), and the `SystemSettings` fields `roundness` and `density`, serialized as `roundness` and `density`. `compose` takes them from COSMIC; they are `None` on every other desktop and platform.
- `ConfigValues::cosmic_radius_m` and `ConfigValues::cosmic_interface_density`, serialized as `cosmicRadiusM` and `cosmicInterfaceDensity`, and the COSMIC files they come from in `raw::files`.

### Changed

- **Breaking:** the pointer or touch enum `Density` is now `InputDensity`, and `Platform::density` is `Platform::input_density`. `Density` is the density of the specification.
- **Breaking:** the enum with `Native`, `Undecorated` and `GtkHeaderless` is now `WindowFrame`, and its parse error `ParseWindowFrameError`, whose message starts with "window frame". The JSON names are the same. `DecorationMode` is the decoration mode of the specification.
- On native Windows and macOS `compose` gives `reduce_motion` as `Some(true)` or `None`: `None`, not `Some(false)`, when the user doesn't ask for reduced motion.
- The rules are tested against the conformance vectors of the OITO2 UI specification 0.8.1 instead of the fixture of the Flutter packages.
- **Breaking:** the crate is now `oito2_ui_core`; it was `oito2_foundation`. Replace the dependency and the `oito2_foundation::` paths.
- The version jumps from 0.2 to 0.8: until 1.0.0 the minor version is the one of the OITO2 UI specification the crate implements. While 0.8.0 is in pre-release the API may change between alphas, so pin the exact version.
- License: GPL-3.0-or-later instead of GPL-3.0-only.
- The `serde` feature needs `serde` 1.0.230 or later; 1.0.229 was yanked.

## [0.2.0] - 2026-12-01

### Added

- `SystemSettings` fields `reduce_motion` (`Option<bool>`), `text_scale_factor` (`Option<f64>`) and `cursor_size` (`Option<u32>`), serialized as `reduceMotion`, `textScaleFactor` and `cursorSize`. They are `None` in `fallback`; `compose` follows the rules of `oito2_ui_settings` on each Linux desktop (GSettings of the GNOME family, Cinnamon and MATE; `kdeglobals`, `kcmfonts` and `kcminputrc` on KDE; `xsettings.xml` on Xfce; COSMIC's and LXQt's cursor size; the portal's `reduced-motion`) and uses the system values elsewhere (`system_reduce_motion`, `system_text_scale_factor`; the cursor size is `None`).
- `RawSettings` fields `xdg_session_type`, `system_reduce_motion` and `system_text_scale_factor`; `ConfigValues` fields `kde_animation_duration_factor`, `kde_force_font_dpi`, `kde_cursor_size`, `xfce_dpi`, `xfce_cursor_size`, `cosmic_cursor_size` and `lxqt_cursor_size`; `RawSettings::gsetting_int` and `gsetting_double`.
- `SettingValue::Int` and `SettingValue::Double`, serialized as JSON numbers.
- Schemas `CINNAMON_INTERFACE`, `CINNAMON`, `MATE_INTERFACE`, `MATE_FONTS` and `MATE_MOUSE`, their keys and those of the GNOME interface and accessibility schemas in `GSETTINGS_KEYS`, and the files `KCMFONTS`, `KCMINPUTRC`, `XSETTINGS`, `COSMIC_CURSOR_SIZE` and `LXQT_SESSION`.

### Changed

- **Breaking:** `SystemSettings`, `RawSettings` and `SettingValue` no longer implement `Eq` (they hold an `f64`); code that builds `SystemSettings` with a struct literal must set the new fields, and a `match` on `SettingValue` must cover the new variants.
- **Breaking:** `raw::files::ALL` is a slice (`&[&str]`) instead of an array, so adding a file no longer changes its type.
- **Breaking:** `OperatingSystem`, `DesktopEnvironment`, `WindowControlStyle`, `DecorationMode`, `AccentColor`, `SettingValue`, `Platform`, `RawSettings`, `ConfigValues`, `SystemSettings`, `ParseDecorationModeError` and `InvalidPositionError` are `#[non_exhaustive]`, so later releases can add variants and fields without breaking code. A `match` on these enums outside the crate needs a `_` arm, and these structs are built from `Platform::new`, `Default::default()` or `SystemSettings::fallback` with their fields set afterwards, instead of a struct literal.
- Parity fixture updated to `oito2_ui` `2f0271b`.

### Fixed

- Linux accent: the settings portal's accent (`raw.system_accent`) now wins over `kdeglobals` and the GNOME key, and the GNOME `accent-color` key is read on GNOME alone. Other desktops that install the GNOME schema (Cinnamon, MATE, Budgie, Xfce, COSMIC...) no longer report its default `#3584E4`; without a portal accent they have none.

## [0.1.1] - 2026-11-17

### Changed

- The README on crates.io shows the oito2_rs header, and the documentation on docs.rs its logo and favicon. No code changes; released with `oito2_settings` 0.1.1, which shares the workspace version.

## [0.1.0] - 2026-11-10

### Added

- `README.md` with usage and features, the GPL-3.0 `LICENSE` in the package, and docs.rs metadata (all features; Linux, Windows and macOS targets).
- `OperatingSystem`, `Density` and `Platform` with the ergonomics flags of `oito2_ui`.
- `DesktopEnvironment` with `detect` from `XDG_CURRENT_DESKTOP` and `DESKTOP_SESSION`.
- `WindowButton`, `WindowButtonLayout` (GNOME, KDE and Xfwm parsers, per-style defaults) and `WindowControlStyle::resolve`.
- `DecorationMode` with `platform_default`, `FromStr` and `ParseDecorationModeError`, moved from `tauri-plugin-oito2-window`.
- `window_menu::{supported, validate_position}`, moved from `tauri-plugin-oito2-window`.
- `AccentColor` with the nine GNOME palette names and their hex values.
- `ColorScheme` with the portal and GNOME preference mappings.
- `raw::{RawSettings, ConfigValues, SettingValue}`, moved from `tauri-plugin-oito2-settings`, with the new optional fields `colorScheme`, `config.kdeLookAndFeelPackage` and `config.cosmicIsDark`, the `schemas` and `files` constants and `GSETTINGS_KEYS` (now with `org.gnome.desktop.interface color-scheme`).
- `SystemSettings` with `fallback` and `compose`, the rules of `oito2_ui_settings` including the color scheme fallback per desktop.
- Parity test against `tests/fixtures/foundation.json` and the composition cases of `oito2_uikit` and `oito2_ui_settings`.

[Unreleased]: https://github.com/oito2/oito2_ui_platform/compare/v0.10.0-alpha.1...HEAD
[0.10.0-alpha.1]: https://github.com/oito2/oito2_ui_platform/compare/v0.9.0-alpha.1...v0.10.0-alpha.1
[0.9.0-alpha.1]: https://github.com/oito2/oito2_ui_platform/compare/v0.8.0-alpha.1...v0.9.0-alpha.1
[0.8.0-alpha.1]: https://github.com/oito2/oito2_ui_platform/compare/v0.2.0...v0.8.0-alpha.1
[0.2.0]: https://github.com/oito2/oito2_ui_platform/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/oito2/oito2_ui_platform/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/oito2/oito2_ui_platform/releases/tag/v0.1.0
