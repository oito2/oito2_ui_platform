🌐 [Português](../../pt-br/reference/json-contract.md) | **English** | 🏠 [Index](../index.md)

---

# JSON Contract

With the `serde` feature, the types serialize to the JSON the oito2 Tauri plugins send to their webview. New fields are always optional; deserialization fills missing fields with their defaults.

## Names

| Type | Format | Values |
|---|---|---|
| `OperatingSystem` | lowercase | `android`, `fuchsia`, `ios`, `linux`, `macos`, `windows` |
| `DesktopEnvironment` | lowercase | `gnome`, `kde`, `xfce`, `budgie`, `cosmic`, `cinnamon`, `mate`, `lxqt`, `pantheon`, `unity`, `unknown` |
| `WindowButton` | lowercase | `minimize`, `maximize`, `close` |
| `WindowControlStyle` | lowercase | `gnome`, `breeze`, `xfwm`, `cosmic`, `windows`, `macos`, `none` |
| `DecorationMode`, `Decoration` | camelCase | `auto`, `clientSide`, `serverSide` |
| `WindowFrame` | kebab-case | `native`, `undecorated`, `gtk-headerless` |
| `AccentColor` | lowercase | `blue`, `teal`, `green`, `yellow`, `orange`, `red`, `pink`, `purple`, `slate` |
| `ColorScheme`, `InputDensity` | lowercase | `light`, `dark`; `pointer`, `touch` |
| `Roundness` | camelCase | `round`, `slightlyRound`, `square` |
| `Density` | lowercase | `compact`, `standard`, `spacious` |
| `SettingValue` | untagged | a JSON string, boolean or number (`Int` for integers, `Double` for numbers with a fraction or exponent) |

## `RawSettings`

```json
{
  "xdgCurrentDesktop": "ubuntu:GNOME",
  "desktopSession": "ubuntu",
  "xdgSessionType": "wayland",
  "gsettings": {
    "org.gnome.desktop.wm.preferences/button-layout": "appmenu:minimize,maximize,close",
    "org.gnome.desktop.a11y.interface/high-contrast": false,
    "org.gnome.desktop.interface/text-scaling-factor": 1.25,
    "org.gnome.desktop.interface/cursor-size": 24
  },
  "config": {
    "kwinButtonsOnLeft": null,
    "kwinButtonsOnRight": null,
    "kdeAccentColor": null,
    "kdeColorScheme": null,
    "kdeLookAndFeelPackage": null,
    "xfwmButtonLayout": null,
    "cosmicShowMinimize": null,
    "cosmicShowMaximize": null,
    "cosmicIsDark": null,
    "cosmicRadiusM": null,
    "cosmicInterfaceDensity": null,
    "kdeAnimationDurationFactor": null,
    "kdeForceFontDpi": null,
    "kdeCursorSize": null,
    "xfceDpi": null,
    "xfceCursorSize": null,
    "cosmicCursorSize": null,
    "lxqtCursorSize": null
  },
  "systemAccent": "#3584E4",
  "toolkitAccent": null,
  "systemHighContrast": false,
  "colorScheme": "dark",
  "systemReduceMotion": null,
  "systemTextScaleFactor": null
}
```

`colorScheme`, `xdgSessionType`, `toolkitAccent`, `systemReduceMotion`, `systemTextScaleFactor`, the numeric `gsettings` values and the `config` fields after `kdeColorScheme` other than `xfwmButtonLayout` and the COSMIC button flags are additions of OITO2 UI Platform to the plugins' original contract.

## `SystemSettings`

```json
{
  "platform": { "os": "linux", "isWeb": false },
  "desktopEnvironment": "gnome",
  "windowControlStyle": "gnome",
  "windowButtonLayout": { "leading": [], "trailing": ["minimize", "maximize", "close"] },
  "accentColor": "#3584E4",
  "colorScheme": "dark",
  "highContrast": false,
  "reduceMotion": null,
  "textScaleFactor": null,
  "cursorSize": null,
  "roundness": null,
  "density": null
}
```

## `Error` (`oito2_ui_platform`)

Serialized only:

```json
{ "kind": "unsupported", "message": "unsupported: watching the settings on this platform" }
```

`kind` is `unsupported` or `internal`; `message` is the error's display text.
