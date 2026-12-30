# Changelog

All notable changes to `oito2_ui_platform` are documented in this file. Up to 0.2.0 the crate was published as `oito2_settings`; those sections keep the names of their time.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.10.0-alpha.1] - 2026-12-30

### Changed

- Implements the OITO2 UI specification 0.10, whose rules for the system settings are the ones of 0.9: the API and the behavior don't change. While 0.10.0 is in pre-release the API may change between alphas, so pin the exact version.

## [0.9.0-alpha.1] - 2026-12-28

### Changed

- Implements the OITO2 UI specification 0.9 and is tested against its new vectors for the system settings. While 0.9.0 is in pre-release the API may change between alphas, so pin the exact version.
- The re-exported `compose` never gives `reduce_motion` as `None` on touch systems and the web (see the `oito2_ui_core` changelog). What is read on Linux, Windows and macOS doesn't change.

## [0.8.0-alpha.1] - 2026-12-27

### Added

- On COSMIC the corner roundness (`corner_radii` of the active theme) and the interface density are read and watched.

### Changed

- **Breaking:** `watch` calls its callback with the current settings when it starts, and then after each change; it used to report only the changes. There is no need to read the settings before watching them.
- `read_system_settings` gives `reduce_motion` as `None` instead of `Some(false)` on Windows and macOS when the user doesn't ask for reduced motion.
- **Breaking:** `foundation::DecorationMode` is now `foundation::WindowFrame`; the old name is the decoration mode of the specification (see the `oito2_ui_core` changelog).
- **Breaking:** the re-exported `SystemSettings` gains `roundness` and `density`, and `foundation::Density` is now `foundation::InputDensity` (see the `oito2_ui_core` changelog).
- **Breaking:** the crate is now `oito2_ui_platform`; it was `oito2_settings`. Replace the dependency and the `oito2_settings::` paths. It depends on `oito2_ui_core`, which replaces `oito2_foundation` and is still re-exported as `foundation`.
- The version jumps from 0.2 to 0.8: until 1.0.0 the minor version is the one of the OITO2 UI specification the crate implements. While 0.8.0 is in pre-release the API may change between alphas, so pin the exact version.
- License: GPL-3.0-or-later instead of GPL-3.0-only.
- The `serde` feature needs `serde` 1.0.230 or later; 1.0.229 was yanked.

### Fixed

- A change made while `watch` was starting could go unreported until the next one.
- On Linux, `watch` sees the configuration files when the configuration home (`$XDG_CONFIG_HOME`, or `~/.config`) is created after it starts, or is deleted and created again.
- On Xfce, properties with a `>` in the value, or with their attributes on several lines, are read.

## [0.2.0] - 2026-12-01

### Changed

- **Breaking:** the re-exported `SystemSettings`, `RawSettings` and `SettingValue` gain new fields and variants and no longer implement `Eq` (see the `oito2_foundation` changelog).
- **Breaking:** `Error` is `#[non_exhaustive]`, so a `match` on it needs a `_` arm; the re-exported `Platform`, `RawSettings`, `ConfigValues`, `SystemSettings` and `SettingValue` are too (see the `oito2_foundation` changelog).
- Linux: the reader collects reduced motion, text scale and cursor size: `XDG_SESSION_TYPE`, integer and double GSettings keys (`SettingValue::Int`, `SettingValue::Double`) of the GNOME, Cinnamon and MATE schemas, `kcmfonts`, `kcminputrc`, `AnimationDurationFactor` of `kdeglobals`, Xfce's `xsettings.xml`, COSMIC's `cursor_size`, LXQt's `session.conf` and the portal's `reduced-motion`. `watch` follows the new schemas (including `org.cinnamon.desktop.interface` and `org.mate.interface`) and files.
- Linux: the settings portal is read in one `ReadAll` call, on a thread of its own while GSettings and the configuration files are read, with a 1 s timeout instead of up to two 500 ms calls per key; a portal that doesn't answer in time leaves every portal value missing until it reports a change. When several portal backends report the appearance namespace, the first one with a key wins.
- Windows: reduced motion from `UISettings.AnimationsEnabled` and the text scale factor from `UISettings.TextScaleFactor`; `watch` also follows `TextScaleFactorChanged` and, where Windows has it, `AnimationsEnabledChanged`.
- macOS: reduced motion from the "Reduce motion" accessibility preference, followed by the accessibility notification `watch` already observes; the text scale factor is `None`.

### Fixed

- Linux `watch`: configuration files that are symbolic links, as with dotfiles managed by GNU Stow, chezmoi or home-manager, are followed: a write to the file a link points to is reported, and when the link points elsewhere the new file is followed.
- Linux `watch`: a file with the name of a configuration directory that doesn't exist yet no longer makes the watcher rebuild its monitors over and over.

## [0.1.1] - 2026-11-17

### Changed

- The README on crates.io shows the oito2_rs header, and the documentation on docs.rs its logo and favicon.

### Fixed

- Linux `watch`: configuration directories that don't exist when the watcher starts (for example `~/.config/cosmic/com.system76.CosmicTk/v1` on a fresh COSMIC session, written only when a setting first leaves its default) are now waited for on their nearest existing ancestor, so the first change made there is reported instead of being missed until the application read the settings again.
- Linux `watch`: a configuration directory that is deleted is reported as a change and watched again when it is created again, and a directory that appears while the monitors are being created is no longer missed.

## [0.1.0] - 2026-11-10

### Added

- `README.md` with usage and features, the GPL-3.0 `LICENSE` in the package, and docs.rs metadata (all features; Linux, Windows and macOS targets).
- `read_raw_settings` and `read_system_settings`, moved from `tauri-plugin-oito2-settings`, plus the re-exports of `oito2_foundation` (`foundation`, `RawSettings`, `SystemSettings`, `Platform`, `ColorScheme`).
- Linux: GSettings through GIO and the `org.freedesktop.appearance` portal keys (`accent-color`, `contrast` and, new, `color-scheme`); `kdeglobals` `[KDE] LookAndFeelPackage` and the COSMIC `is_dark` flag in the configuration values.
- Windows: the color scheme from the brightness of the system background color, next to the accent and high-contrast readers.
- macOS: the color scheme from the `AppleInterfaceStyle` user default, next to the accent and "Increase contrast" readers.
- `Error` (`Unsupported`, `Internal`) with the `{kind, message}` JSON shape of the plugins.
- `examples/print_settings.rs`, which with the `watch` feature also prints every change.
- `watch` and `SettingsWatcher` (feature `watch`), on Linux, Windows and macOS. Linux: GSettings signals, file monitors on the configuration directories and the portal's `SettingChanged` signal on a GLib main context of the watcher's own thread, so no application main loop is needed; one callback per burst of changes (150 ms debounce), only when the settings differ; stops on drop. Windows: the `UISettings.ColorValuesChanged` and `AccessibilitySettings.HighContrastChanged` events. macOS: the `NSSystemColorsDidChangeNotification`, `AppleInterfaceThemeChangedNotification` (distributed) and `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification` notifications, delivered through the application's main run loop. Other platforms return `Error::Unsupported`.

[Unreleased]: https://github.com/oito2/oito2_ui_platform/compare/v0.10.0-alpha.1...HEAD
[0.10.0-alpha.1]: https://github.com/oito2/oito2_ui_platform/compare/v0.9.0-alpha.1...v0.10.0-alpha.1
[0.9.0-alpha.1]: https://github.com/oito2/oito2_ui_platform/compare/v0.8.0-alpha.1...v0.9.0-alpha.1
[0.8.0-alpha.1]: https://github.com/oito2/oito2_ui_platform/compare/v0.2.0...v0.8.0-alpha.1
[0.2.0]: https://github.com/oito2/oito2_ui_platform/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/oito2/oito2_ui_platform/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/oito2/oito2_ui_platform/releases/tag/v0.1.0
