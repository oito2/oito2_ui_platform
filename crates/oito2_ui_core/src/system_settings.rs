// Copyright (C) 2026  OITO2
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! The operating system preferences that shape an app, derived from the
//! platform or composed from what a reader collected.

use crate::raw::schemas;
use crate::{
    AccentColor, ColorScheme, Density, DesktopEnvironment, Platform, RawSettings, Roundness,
    WindowButton, WindowButtonLayout, WindowControlStyle,
};

/// The operating system preferences that shape an OITO2 app: platform,
/// desktop environment, window controls, accent color, color scheme,
/// contrast, motion, text scale, cursor size, corner roundness and density.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub struct SystemSettings {
    /// The platform the app runs on.
    pub platform: Platform,
    /// The Linux desktop environment, or `None` outside native Linux.
    pub desktop_environment: Option<DesktopEnvironment>,
    /// The visual family of the window control buttons.
    pub window_control_style: WindowControlStyle,
    /// The order and side of the window control buttons.
    pub window_button_layout: WindowButtonLayout,
    /// The system accent color as `#RRGGBB`, or `None` when the system has
    /// none or it is unknown.
    pub accent_color: Option<String>,
    /// The light or dark scheme the system asks for, or `None` when it states
    /// no preference or the preference is unknown.
    pub color_scheme: Option<ColorScheme>,
    /// Whether the system asks for high contrast.
    pub high_contrast: bool,
    /// Whether the system asks for reduced motion, or `None` when it is
    /// unknown. True when the user turned animations off or asked for
    /// reduced motion in the system settings.
    pub reduce_motion: Option<bool>,
    /// The factor the system scales text by, or `None` when it is unknown;
    /// 1.0 is text at its normal size. This is the system preference as
    /// read; a toolkit may already apply it to the text it draws.
    pub text_scale_factor: Option<f64>,
    /// The mouse cursor size in logical pixels, or `None` when it is unknown
    /// or left to the cursor theme's default.
    pub cursor_size: Option<u32>,
    /// The corner roundness the desktop asks for, or `None` when it has no
    /// such setting or it is unknown.
    pub roundness: Option<Roundness>,
    /// The interface density the desktop asks for, or `None` when it has no
    /// such setting or it is unknown.
    pub density: Option<Density>,
}

impl SystemSettings {
    /// Settings derived from `platform` only.
    ///
    /// On native Linux the desktop environment is `desktop_environment`, or
    /// [`DesktopEnvironment::Unknown`] when `None`; elsewhere it is `None`.
    /// The control style and button layout follow
    /// [`WindowControlStyle::resolve`] and [`WindowButtonLayout::default_for`];
    /// there is no accent color, no color scheme preference, high contrast
    /// is off, and motion, text scale, cursor size, roundness and density are
    /// unknown.
    pub fn fallback(platform: Platform, desktop_environment: Option<DesktopEnvironment>) -> Self {
        let environment = if platform.is_linux() && platform.is_desktop_native() {
            Some(desktop_environment.unwrap_or(DesktopEnvironment::Unknown))
        } else {
            None
        };
        let style = WindowControlStyle::resolve(platform, environment);
        Self {
            platform,
            desktop_environment: environment,
            window_control_style: style,
            window_button_layout: WindowButtonLayout::default_for(style),
            accent_color: None,
            color_scheme: None,
            high_contrast: false,
            reduce_motion: None,
            text_scale_factor: None,
            cursor_size: None,
            roundness: None,
            density: None,
        }
    }

    /// Turns the values a reader collected into the settings of `platform`.
    ///
    /// On native Linux the desktop environment comes from the session
    /// variables and decides which store each value comes from:
    ///
    /// - Button layout: `button-layout` of the GNOME, Cinnamon or MATE window
    ///   manager schema; `ButtonsOnLeft`/`ButtonsOnRight` of `kwinrc` on KDE
    ///   (`MS`/`HIAX` when missing); `button_layout` of `xfwm4.xml` on Xfce
    ///   (`O|SHMC` when missing); the `show_minimize`/`show_maximize` flags on
    ///   COSMIC (a missing flag shows the button). A missing GNOME-style key
    ///   uses the style's default layout.
    /// - Accent: the settings portal's accent in `raw.system_accent`; without
    ///   it, `AccentColor` of `kdeglobals` on KDE and the named `accent-color`
    ///   of the GNOME palette on GNOME alone. Other desktops may install the
    ///   GNOME schema without using it, so its key is not read there. When
    ///   none of these gives a color, the toolkit's accent in
    ///   `raw.toolkit_accent`.
    /// - High contrast: the system preference, or a `kdeglobals` color scheme
    ///   containing "contrast" on KDE, or the `high-contrast` key or a GTK
    ///   theme containing "highcontrast" elsewhere.
    /// - Color scheme: the portal value in `raw.color_scheme`; when it states
    ///   no preference, `color-scheme` of the GNOME interface schema on the
    ///   GNOME family, Cinnamon and MATE, a `kdeglobals` color scheme or
    ///   look-and-feel package containing "dark" on KDE, the `is_dark` flag on
    ///   COSMIC; Xfce and LXQt have no store beyond the portal.
    ///
    /// - Reduced motion: true when any source asks for it, false when a
    ///   source states no such preference, `None` when none is available.
    ///   The sources are the portal value in `raw.system_reduce_motion`, and
    ///   `enable-animations` turned off or a11y `reduced-motion` set to
    ///   `reduce` on the GNOME family; `enable-animations` of the Cinnamon
    ///   interface schema or `desktop-effects-workspace` of `org.cinnamon`
    ///   turned off on Cinnamon; `enable-animations` or
    ///   `gtk-enable-animations` of the MATE interface schema turned off on
    ///   MATE; `AnimationDurationFactor` of `kdeglobals` equal to 0 on KDE
    ///   (a missing factor states no preference). Xfce, LXQt and COSMIC have
    ///   only the portal.
    /// - Text scale factor: `text-scaling-factor` of the GNOME interface
    ///   schema (GNOME family) or the Cinnamon one (Cinnamon), when above 0;
    ///   a font DPI divided by 96 elsewhere: `dpi` of `org.mate.font-rendering`
    ///   on MATE (`None` while it is 0, the automatic DPI), `forceFontDPI` of
    ///   `kcmfonts` on KDE on X11 (1.0 while it isn't forced, and always 1.0
    ///   in a Wayland session) and `Xft/DPI` of `xsettings.xml` on Xfce (1.0
    ///   without it, `None` for the automatic DPI). COSMIC and LXQt have no
    ///   text scale setting.
    /// - Cursor size: `cursor-size` of the GNOME interface schema (GNOME
    ///   family), the Cinnamon one (Cinnamon) or `org.mate.peripherals-mouse`
    ///   (MATE); `cursorSize` of `kcminputrc` on KDE (24 without it),
    ///   `Gtk/CursorThemeSize` of `xsettings.xml` on Xfce, COSMIC's
    ///   `cursor_size` and `cursor_size` of LXQt's `session.conf`. Sizes of 0
    ///   or less are the cursor theme's default and read as `None`.
    ///
    /// Outside native Linux only the system accent, high contrast, color
    /// scheme, reduced motion and text scale factor count; the cursor size is
    /// `None` and everything else follows [`SystemSettings::fallback`].
    ///
    /// On native Windows and macOS the reduced motion is `Some(true)` or `None`,
    /// never `Some(false)`. On touch systems and the web it is never `None`:
    /// it is `Some(false)` when nothing is reported.
    ///
    /// The roundness and the density come from COSMIC alone and are `None` on
    /// every other desktop and platform. The roundness follows the `radius_m`
    /// of its active theme: less than 0.5 away from 16 is
    /// [`Roundness::Round`], less than 0.5 away from 8 is
    /// [`Roundness::SlightlyRound`] and any other number is
    /// [`Roundness::Square`]. The density is the `Compact`, `Standard` or
    /// `Spacious` of its `interface_density`.
    pub fn compose(raw: &RawSettings, platform: Platform) -> Self {
        let environment = if platform.is_linux() && platform.is_desktop_native() {
            Some(DesktopEnvironment::detect(
                raw.xdg_current_desktop.as_deref(),
                raw.desktop_session.as_deref(),
            ))
        } else {
            None
        };
        let fallback = Self::fallback(platform, environment);
        let layout = environment.and_then(|environment| button_layout(raw, environment));
        let cosmic = (environment == Some(DesktopEnvironment::Cosmic)).then_some(&raw.config);
        Self {
            platform,
            desktop_environment: environment,
            window_control_style: fallback.window_control_style,
            window_button_layout: layout.unwrap_or(fallback.window_button_layout),
            accent_color: match environment {
                Some(environment) => linux_accent(raw, environment),
                None => raw.system_accent.clone(),
            },
            color_scheme: match environment {
                Some(environment) => raw
                    .color_scheme
                    .or_else(|| linux_color_scheme(raw, environment)),
                None => raw.color_scheme,
            },
            high_contrast: raw.system_high_contrast
                || environment.is_some_and(|environment| linux_high_contrast(raw, environment)),
            reduce_motion: match environment {
                Some(environment) => linux_reduce_motion(raw, environment),
                // Native Windows and macOS only report that the user asked
                // for it.
                None if platform.is_desktop_native() => {
                    raw.system_reduce_motion.filter(|reduce| *reduce)
                }
                // Touch systems and the web always report the preference, so
                // no report means that nobody asked for it.
                None => Some(raw.system_reduce_motion.unwrap_or(false)),
            },
            text_scale_factor: match environment {
                Some(environment) => linux_text_scale_factor(raw, environment),
                None => raw.system_text_scale_factor,
            },
            cursor_size: environment.and_then(|environment| linux_cursor_size(raw, environment)),
            roundness: cosmic
                .and_then(|config| cosmic_roundness(config.cosmic_radius_m.as_deref()?)),
            density: cosmic
                .and_then(|config| cosmic_density(config.cosmic_interface_density.as_deref()?)),
        }
    }
}

/// The roundness COSMIC's `radius_m` stands for, or `None` when it isn't a
/// number.
fn cosmic_roundness(radius: &str) -> Option<Roundness> {
    let radius: f64 = radius.trim().parse().ok()?;
    if (radius - 16.0).abs() < 0.5 {
        Some(Roundness::Round)
    } else if (radius - 8.0).abs() < 0.5 {
        Some(Roundness::SlightlyRound)
    } else {
        Some(Roundness::Square)
    }
}

/// The density COSMIC's `interface_density` names, or `None` for any other
/// content.
fn cosmic_density(density: &str) -> Option<Density> {
    match density.trim() {
        "Compact" => Some(Density::Compact),
        "Standard" => Some(Density::Standard),
        "Spacious" => Some(Density::Spacious),
        _ => None,
    }
}

/// The window button layout of `environment`, or `None` to use the default.
fn button_layout(raw: &RawSettings, environment: DesktopEnvironment) -> Option<WindowButtonLayout> {
    let gnome_layout = |schema: &str| {
        raw.gsetting_text(schema, "button-layout")
            .map(WindowButtonLayout::parse_gnome)
    };
    match environment {
        DesktopEnvironment::Kde => Some(WindowButtonLayout::parse_kde(
            raw.config.kwin_buttons_on_left.as_deref().unwrap_or("MS"),
            raw.config
                .kwin_buttons_on_right
                .as_deref()
                .unwrap_or("HIAX"),
        )),
        DesktopEnvironment::Xfce => Some(WindowButtonLayout::parse_xfwm(
            raw.config.xfwm_button_layout.as_deref().unwrap_or("O|SHMC"),
        )),
        DesktopEnvironment::Cosmic => {
            let mut trailing = Vec::with_capacity(3);
            if raw.config.cosmic_show_minimize.unwrap_or(true) {
                trailing.push(WindowButton::Minimize);
            }
            if raw.config.cosmic_show_maximize.unwrap_or(true) {
                trailing.push(WindowButton::Maximize);
            }
            trailing.push(WindowButton::Close);
            Some(WindowButtonLayout::new(Vec::new(), trailing))
        }
        DesktopEnvironment::Cinnamon => gnome_layout(schemas::CINNAMON_WM),
        DesktopEnvironment::Mate => gnome_layout(schemas::MATE_WM),
        _ => gnome_layout(schemas::GNOME_WM),
    }
}

/// The Linux accent: the portal's, else KDE's or GNOME's named accent, else
/// the toolkit's.
fn linux_accent(raw: &RawSettings, environment: DesktopEnvironment) -> Option<String> {
    if let Some(portal) = raw.system_accent.as_deref().filter(|c| !c.is_empty()) {
        return Some(portal.to_owned());
    }
    let desktop = match environment {
        DesktopEnvironment::Kde => raw
            .config
            .kde_accent_color
            .as_deref()
            .filter(|c| !c.is_empty())
            .map(str::to_owned),
        DesktopEnvironment::Gnome => raw
            .gsetting_text(schemas::GNOME_INTERFACE, "accent-color")
            .and_then(AccentColor::from_name)
            .map(|accent| accent.hex().to_owned()),
        _ => None,
    };
    desktop.or_else(|| raw.toolkit_accent.clone().filter(|c| !c.is_empty()))
}

/// Whether the Linux desktop asks for high contrast.
fn linux_high_contrast(raw: &RawSettings, environment: DesktopEnvironment) -> bool {
    if environment == DesktopEnvironment::Kde {
        return raw
            .config
            .kde_color_scheme
            .as_deref()
            .is_some_and(|scheme| scheme.to_lowercase().contains("contrast"));
    }
    if raw.gsetting_flag(schemas::GNOME_A11Y, "high-contrast") == Some(true) {
        return true;
    }
    raw.gsetting_text(schemas::GNOME_INTERFACE, "gtk-theme")
        .is_some_and(|theme| theme.to_lowercase().contains("highcontrast"))
}

/// The scheme the Linux desktop's own store asks for, when the portal states
/// no preference.
fn linux_color_scheme(raw: &RawSettings, environment: DesktopEnvironment) -> Option<ColorScheme> {
    match environment {
        DesktopEnvironment::Kde => raw
            .config
            .kde_color_scheme
            .as_deref()
            .or(raw.config.kde_look_and_feel_package.as_deref())
            .filter(|name| name.to_lowercase().contains("dark"))
            .map(|_| ColorScheme::Dark),
        DesktopEnvironment::Cosmic => raw.config.cosmic_is_dark.map(|dark| {
            if dark {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            }
        }),
        DesktopEnvironment::Xfce | DesktopEnvironment::Lxqt => None,
        _ => raw
            .gsetting_text(schemas::GNOME_INTERFACE, "color-scheme")
            .and_then(ColorScheme::from_gnome_preference),
    }
}

/// The font DPI that stands for a text scale factor of 1.0.
const BASE_DPI: f64 = 96.0;

/// The KDE cursor size when `kcminputrc` sets none.
const KDE_DEFAULT_CURSOR_SIZE: i64 = 24;

/// Whether the Linux desktop asks for reduced motion: true when any source
/// asks for it, false when a source states no such preference, `None` when
/// none is available.
fn linux_reduce_motion(raw: &RawSettings, environment: DesktopEnvironment) -> Option<bool> {
    // A turned-off animation switch asks for reduced motion.
    let animations_off = |schema: &str, key: &str| raw.gsetting_flag(schema, key).map(|on| !on);
    let mut answers = vec![raw.system_reduce_motion];
    match environment {
        DesktopEnvironment::Kde => {
            let factor = raw
                .config
                .kde_animation_duration_factor
                .as_deref()
                .and_then(|factor| factor.trim().parse::<f64>().ok());
            // A missing factor is KDE's default speed.
            answers.push(Some(factor == Some(0.0)));
        }
        DesktopEnvironment::Cinnamon => {
            answers.push(animations_off(
                schemas::CINNAMON_INTERFACE,
                "enable-animations",
            ));
            answers.push(animations_off(
                schemas::CINNAMON,
                "desktop-effects-workspace",
            ));
        }
        DesktopEnvironment::Mate => {
            answers.push(animations_off(schemas::MATE_INTERFACE, "enable-animations"));
            answers.push(animations_off(
                schemas::MATE_INTERFACE,
                "gtk-enable-animations",
            ));
        }
        DesktopEnvironment::Xfce | DesktopEnvironment::Lxqt | DesktopEnvironment::Cosmic => {}
        _ => {
            answers.push(animations_off(
                schemas::GNOME_INTERFACE,
                "enable-animations",
            ));
            answers.push(
                match raw.gsetting_text(schemas::GNOME_A11Y, "reduced-motion") {
                    Some("reduce") => Some(true),
                    Some("no-preference") => Some(false),
                    _ => None,
                },
            );
        }
    }
    if answers.contains(&Some(true)) {
        Some(true)
    } else if answers.contains(&Some(false)) {
        Some(false)
    } else {
        None
    }
}

/// Converts a font DPI to a text scale factor; 0 or less is the automatic
/// DPI and gives `None`.
fn from_dpi(dpi: Option<f64>) -> Option<f64> {
    dpi.filter(|dpi| *dpi > 0.0).map(|dpi| dpi / BASE_DPI)
}

/// Parses an integer written in a configuration file.
fn parse_int(value: &str) -> Option<i64> {
    value.trim().parse().ok()
}

/// The text scale factor of the Linux desktop, or `None` when it has no such
/// setting or leaves it to the automatic DPI.
fn linux_text_scale_factor(raw: &RawSettings, environment: DesktopEnvironment) -> Option<f64> {
    let gnome_factor = |schema: &str| {
        raw.gsetting_double(schema, "text-scaling-factor")
            .filter(|factor| *factor > 0.0)
    };
    match environment {
        DesktopEnvironment::Kde => {
            // Plasma applies the forced font DPI on X11 only.
            if raw.xdg_session_type.as_deref() == Some("wayland") {
                return Some(1.0);
            }
            let dpi = raw.config.kde_force_font_dpi.as_deref().and_then(parse_int);
            // An unforced DPI leaves text at its normal size.
            Some(from_dpi(dpi.map(|dpi| dpi as f64)).unwrap_or(1.0))
        }
        DesktopEnvironment::Xfce => match raw.config.xfce_dpi.as_deref() {
            // Without the property Xfce uses its default of 96 DPI.
            None => Some(1.0),
            Some(dpi) => from_dpi(parse_int(dpi).map(|dpi| dpi as f64)),
        },
        DesktopEnvironment::Mate => from_dpi(raw.gsetting_double(schemas::MATE_FONTS, "dpi")),
        DesktopEnvironment::Cinnamon => gnome_factor(schemas::CINNAMON_INTERFACE),
        DesktopEnvironment::Cosmic | DesktopEnvironment::Lxqt => None,
        _ => gnome_factor(schemas::GNOME_INTERFACE),
    }
}

/// The cursor size of the Linux desktop, or `None` when it is unknown or
/// left to the cursor theme's default.
fn linux_cursor_size(raw: &RawSettings, environment: DesktopEnvironment) -> Option<u32> {
    let size = match environment {
        DesktopEnvironment::Kde => match raw.config.kde_cursor_size.as_deref() {
            None => Some(KDE_DEFAULT_CURSOR_SIZE),
            Some(size) => parse_int(size),
        },
        DesktopEnvironment::Xfce => raw.config.xfce_cursor_size.as_deref().and_then(parse_int),
        DesktopEnvironment::Cosmic => raw.config.cosmic_cursor_size,
        DesktopEnvironment::Lxqt => raw.config.lxqt_cursor_size.as_deref().and_then(parse_int),
        DesktopEnvironment::Cinnamon => {
            raw.gsetting_int(schemas::CINNAMON_INTERFACE, "cursor-size")
        }
        DesktopEnvironment::Mate => raw.gsetting_int(schemas::MATE_MOUSE, "cursor-size"),
        _ => raw.gsetting_int(schemas::GNOME_INTERFACE, "cursor-size"),
    };
    // Sizes of 0 or less are the cursor theme's default.
    size.filter(|size| *size > 0)
        .and_then(|size| u32::try_from(size).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OperatingSystem;

    #[cfg(feature = "serde")]
    #[test]
    fn serializes_in_camel_case() {
        let settings = SystemSettings::fallback(
            Platform::new(OperatingSystem::Linux, false),
            Some(DesktopEnvironment::Kde),
        );
        let json = serde_json::to_value(&settings).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "platform": { "os": "linux", "isWeb": false },
                "desktopEnvironment": "kde",
                "windowControlStyle": "breeze",
                "windowButtonLayout": { "leading": [], "trailing": ["minimize", "maximize", "close"] },
                "accentColor": null,
                "colorScheme": null,
                "highContrast": false,
                "reduceMotion": null,
                "textScaleFactor": null,
                "cursorSize": null,
                "roundness": null,
                "density": null
            })
        );
        let back: SystemSettings = serde_json::from_value(json).unwrap();
        assert_eq!(back, settings);
    }

    #[test]
    fn fallback_outside_linux_has_no_environment() {
        let settings = SystemSettings::fallback(
            Platform::new(OperatingSystem::Linux, true),
            Some(DesktopEnvironment::Kde),
        );
        assert_eq!(settings.desktop_environment, None);
        assert_eq!(settings.window_control_style, WindowControlStyle::None);
        assert!(settings.window_button_layout.is_empty());
    }
}
