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

//! Reads the desktop configuration files under `XDG_CONFIG_HOME`.

use std::path::{Path, PathBuf};

use oito2_ui_core::raw::files;

use crate::ConfigValues;
use crate::parsers::{
    cosmic_bool, cosmic_optional_int, cosmic_radius_m, ini_value, kde_color, xfconf_property,
};

/// The largest configuration file read, in bytes; larger files are ignored.
const MAX_FILE_SIZE: u64 = 1024 * 1024;

/// Returns the configuration directory: `XDG_CONFIG_HOME` when it is set to
/// an absolute path, else `HOME/.config`, or `None` without either.
pub fn config_home(xdg_config_home: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    match (xdg_config_home, home) {
        (Some(xdg), _) if !xdg.is_empty() && Path::new(xdg).is_absolute() => {
            Some(PathBuf::from(xdg))
        }
        (_, Some(home)) if !home.is_empty() => Some(Path::new(home).join(".config")),
        _ => None,
    }
}

/// Reads `relative` under `home` as text, or `None` when it is missing,
/// unreadable or larger than 1 MiB.
fn read(home: &Path, relative: &str) -> Option<String> {
    let path = home.join(relative);
    let metadata = std::fs::metadata(&path).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_FILE_SIZE {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

/// Reads the `radius_m` of the COSMIC theme that is active: the dark one
/// unless `is_dark` is false. The older version of the theme is read when the
/// newer file is missing.
fn read_cosmic_radius(home: &Path, is_dark: Option<bool>) -> Option<String> {
    let (current, older) = if is_dark == Some(false) {
        (files::COSMIC_LIGHT_RADII, files::COSMIC_LIGHT_RADII_V1)
    } else {
        (files::COSMIC_DARK_RADII, files::COSMIC_DARK_RADII_V1)
    };
    let content = read(home, current).or_else(|| read(home, older))?;
    cosmic_radius_m(&content)
}

/// Extracts the values the settings need from the KDE, Xfce, COSMIC and LXQt
/// files under `home`, reading each file once; missing files leave their
/// values empty.
pub fn read_config(home: &Path) -> ConfigValues {
    let kwinrc = read(home, files::KWINRC).unwrap_or_default();
    let kdeglobals = read(home, files::KDEGLOBALS).unwrap_or_default();
    let kcmfonts = read(home, files::KCMFONTS).unwrap_or_default();
    let kcminputrc = read(home, files::KCMINPUTRC).unwrap_or_default();
    let xfwm = read(home, files::XFWM).unwrap_or_default();
    let xsettings = read(home, files::XSETTINGS).unwrap_or_default();
    let lxqt_session = read(home, files::LXQT_SESSION).unwrap_or_default();
    let cosmic_flag = |relative| read(home, relative).and_then(|content| cosmic_bool(&content));
    let decoration = "org.kde.kdecoration2";
    let mut values = ConfigValues::default();
    values.kwin_buttons_on_left = ini_value(&kwinrc, decoration, "ButtonsOnLeft");
    values.kwin_buttons_on_right = ini_value(&kwinrc, decoration, "ButtonsOnRight");
    values.kde_accent_color =
        ini_value(&kdeglobals, "General", "AccentColor").and_then(|value| kde_color(&value));
    values.kde_color_scheme = ini_value(&kdeglobals, "General", "ColorScheme");
    values.kde_look_and_feel_package = ini_value(&kdeglobals, "KDE", "LookAndFeelPackage");
    values.xfwm_button_layout = xfconf_property(&xfwm, "button_layout");
    values.cosmic_show_minimize = cosmic_flag(files::COSMIC_MINIMIZE);
    values.cosmic_show_maximize = cosmic_flag(files::COSMIC_MAXIMIZE);
    values.cosmic_is_dark = cosmic_flag(files::COSMIC_DARK);
    values.cosmic_radius_m = read_cosmic_radius(home, values.cosmic_is_dark);
    values.cosmic_interface_density =
        read(home, files::COSMIC_DENSITY).map(|content| content.trim().to_owned());
    values.kde_animation_duration_factor = ini_value(&kdeglobals, "KDE", "AnimationDurationFactor");
    values.kde_force_font_dpi = ini_value(&kcmfonts, "General", "forceFontDPI");
    values.kde_cursor_size = ini_value(&kcminputrc, "Mouse", "cursorSize");
    values.xfce_dpi = xfconf_property(&xsettings, "DPI");
    values.xfce_cursor_size = xfconf_property(&xsettings, "CursorThemeSize");
    values.cosmic_cursor_size =
        read(home, files::COSMIC_CURSOR_SIZE).and_then(|content| cosmic_optional_int(&content));
    values.lxqt_cursor_size = ini_value(&lxqt_session, "Mouse", "cursor_size");
    values
}

#[cfg(any(feature = "watch", test))]
/// The directories whose files hold settings, with the file names that matter
/// in each, in the order of [`files::ALL`].
pub fn watched_files(home: &Path) -> Vec<(PathBuf, Vec<String>)> {
    let mut by_directory: Vec<(PathBuf, Vec<String>)> = Vec::new();
    for relative in files::ALL {
        let path = home.join(relative);
        let (Some(directory), Some(name)) = (path.parent(), path.file_name()) else {
            continue;
        };
        let name = name.to_string_lossy().into_owned();
        match by_directory.iter_mut().find(|(dir, _)| dir == directory) {
            Some((_, names)) => names.push(name),
            None => by_directory.push((directory.to_path_buf(), vec![name])),
        }
    }
    by_directory
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Creates an empty temporary configuration directory for one test.
    fn temp_home(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("oito2-platform-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(home: &Path, relative: &str, content: &str) {
        let path = home.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    #[test]
    fn resolves_the_config_home() {
        assert_eq!(
            config_home(Some("/x"), Some("/home/a")),
            Some(PathBuf::from("/x"))
        );
        assert_eq!(
            config_home(Some(""), Some("/home/a")),
            Some(PathBuf::from("/home/a/.config"))
        );
        assert_eq!(
            config_home(Some("relative/config"), Some("/home/a")),
            Some(PathBuf::from("/home/a/.config"))
        );
        assert_eq!(config_home(Some("relative/config"), None), None);
        assert_eq!(config_home(None, None), None);
    }

    #[test]
    fn reads_every_desktop_file() {
        let home = temp_home("read");
        write(
            &home,
            files::KWINRC,
            "[org.kde.kdecoration2]\nButtonsOnLeft=X\nButtonsOnRight=IA\n",
        );
        write(
            &home,
            files::KDEGLOBALS,
            "[General]\nAccentColor=61,174,233\nColorScheme=BreezeHighContrast\n\n[KDE]\nLookAndFeelPackage=org.kde.breezedark.desktop\nAnimationDurationFactor=0\n",
        );
        write(
            &home,
            files::XFWM,
            r#"<channel name="xfwm4"><property name="general" type="empty"><property name="button_layout" type="string" value="CMH|"/></property></channel>"#,
        );
        write(&home, files::COSMIC_MINIMIZE, "false");
        write(&home, files::COSMIC_MAXIMIZE, "true\n");
        write(&home, files::COSMIC_DARK, "true");
        write(&home, files::COSMIC_DARK_RADII, "(radius_m: (8.0, 8.0))");
        write(&home, files::COSMIC_DENSITY, "Spacious\n");
        write(&home, files::KCMFONTS, "[General]\nforceFontDPI=144\n");
        write(&home, files::KCMINPUTRC, "[Mouse]\ncursorSize=48\n");
        write(
            &home,
            files::XSETTINGS,
            r#"<channel name="xsettings"><property name="Xft" type="empty"><property name="DPI" type="int" value="120"/></property><property name="Gtk" type="empty"><property name="CursorThemeSize" type="int" value="32"/></property></channel>"#,
        );
        write(&home, files::COSMIC_CURSOR_SIZE, "Some(40)\n");
        write(&home, files::LXQT_SESSION, "[Mouse]\ncursor_size=36\n");
        let values = read_config(&home);
        assert_eq!(values.kwin_buttons_on_left.as_deref(), Some("X"));
        assert_eq!(values.kwin_buttons_on_right.as_deref(), Some("IA"));
        assert_eq!(values.kde_accent_color.as_deref(), Some("#3DAEE9"));
        assert_eq!(
            values.kde_color_scheme.as_deref(),
            Some("BreezeHighContrast")
        );
        assert_eq!(
            values.kde_look_and_feel_package.as_deref(),
            Some("org.kde.breezedark.desktop")
        );
        assert_eq!(values.xfwm_button_layout.as_deref(), Some("CMH|"));
        assert_eq!(values.cosmic_show_minimize, Some(false));
        assert_eq!(values.cosmic_show_maximize, Some(true));
        assert_eq!(values.cosmic_is_dark, Some(true));
        assert_eq!(values.cosmic_radius_m.as_deref(), Some("8.0"));
        assert_eq!(values.cosmic_interface_density.as_deref(), Some("Spacious"));
        assert_eq!(values.kde_animation_duration_factor.as_deref(), Some("0"));
        assert_eq!(values.kde_force_font_dpi.as_deref(), Some("144"));
        assert_eq!(values.kde_cursor_size.as_deref(), Some("48"));
        assert_eq!(values.xfce_dpi.as_deref(), Some("120"));
        assert_eq!(values.xfce_cursor_size.as_deref(), Some("32"));
        assert_eq!(values.cosmic_cursor_size, Some(40));
        assert_eq!(values.lxqt_cursor_size.as_deref(), Some("36"));
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn reads_the_radius_of_the_active_cosmic_theme() {
        let home = temp_home("radius");
        let radius = || read_config(&home).cosmic_radius_m;
        write(&home, files::COSMIC_DARK_RADII_V1, "(radius_m: (1.0))");
        write(&home, files::COSMIC_LIGHT_RADII_V1, "(radius_m: (2.0))");
        // The dark theme is active without a flag or with an invalid one.
        assert_eq!(radius().as_deref(), Some("1.0"));
        write(&home, files::COSMIC_DARK, "maybe");
        assert_eq!(radius().as_deref(), Some("1.0"));
        write(&home, files::COSMIC_DARK, "false");
        assert_eq!(radius().as_deref(), Some("2.0"));

        // The newer version of each theme wins.
        write(&home, files::COSMIC_DARK_RADII, "(radius_m: (3.0))");
        write(&home, files::COSMIC_LIGHT_RADII, "(radius_m: (4.0))");
        assert_eq!(radius().as_deref(), Some("4.0"));
        write(&home, files::COSMIC_DARK, "true");
        assert_eq!(radius().as_deref(), Some("3.0"));

        // A newer file without a radius doesn't fall back to the older one.
        write(&home, files::COSMIC_DARK_RADII, "()");
        assert_eq!(radius(), None);
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn leaves_missing_files_empty() {
        let home = temp_home("missing");
        assert_eq!(read_config(&home), ConfigValues::default());
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn groups_the_watched_files_by_directory() {
        let home = PathBuf::from("/c");
        let watched = watched_files(&home);
        assert_eq!(watched.len(), 10);
        assert_eq!(
            watched[0],
            (
                PathBuf::from("/c"),
                vec![
                    "kwinrc".to_owned(),
                    "kdeglobals".to_owned(),
                    "kcmfonts".to_owned(),
                    "kcminputrc".to_owned()
                ]
            )
        );
        assert_eq!(
            watched[1].1,
            vec!["xfwm4.xml".to_owned(), "xsettings.xml".to_owned()]
        );
        assert_eq!(
            watched[2].1,
            vec![
                "show_minimize".to_owned(),
                "show_maximize".to_owned(),
                "interface_density".to_owned()
            ]
        );
        assert_eq!(
            watched[3],
            (
                PathBuf::from("/c/cosmic/com.system76.CosmicTheme.Mode/v1"),
                vec!["is_dark".to_owned()]
            )
        );
        for (index, theme) in ["Dark/v2", "Light/v2", "Dark/v1", "Light/v1"]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                watched[4 + index],
                (
                    PathBuf::from(format!("/c/cosmic/com.system76.CosmicTheme.{theme}")),
                    vec!["corner_radii".to_owned()]
                )
            );
        }
        assert_eq!(
            watched[8],
            (
                PathBuf::from("/c/cosmic/com.system76.CosmicComp/v1"),
                vec!["cursor_size".to_owned()]
            )
        );
        assert_eq!(
            watched[9],
            (PathBuf::from("/c/lxqt"), vec!["session.conf".to_owned()])
        );
    }
}
