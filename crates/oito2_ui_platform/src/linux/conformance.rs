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

//! Runs the `platform/system-settings` vectors of the OITO2 UI specification:
//! the files and the portal values of each case go through this crate's
//! readers, and the result is composed.

use std::collections::HashMap;
use std::path::PathBuf;

use gio::prelude::*;
use oito2_ui_core::{OperatingSystem, Platform, SystemSettings, WindowButton};
use serde_json::{Value, json};

use super::portal;
use crate::{ColorScheme, RawSettings, SettingValue};

/// The members of a JSON object.
fn members(value: &Value) -> impl Iterator<Item = (&String, &Value)> {
    value.as_object().expect("object").iter()
}

/// A string member of `value`, or `None` when it is left out.
fn text(value: &Value, key: &str) -> Option<String> {
    value[key].as_str().map(str::to_owned)
}

/// The GSettings value a JSON value stands for: a number with a decimal point
/// is a double and one without it an integer.
fn setting(value: &Value) -> SettingValue {
    match value {
        Value::String(text) => SettingValue::Text(text.clone()),
        Value::Bool(flag) => SettingValue::Flag(*flag),
        number => number.as_i64().map_or_else(
            || SettingValue::Double(number.as_f64().expect("number")),
            SettingValue::Int,
        ),
    }
}

/// The D-Bus value a portal value of a case stands for: a list of numbers is a
/// tuple of doubles and a number an unsigned integer.
fn variant(value: &Value) -> glib::Variant {
    match value {
        Value::String(text) => text.to_variant(),
        Value::Bool(flag) => flag.to_variant(),
        Value::Array(numbers) => glib::Variant::tuple_from_iter(
            numbers
                .iter()
                .map(|number| number.as_f64().expect("number").to_variant()),
        ),
        number => u32::try_from(number.as_u64().expect("unsigned integer"))
            .expect("32-bit integer")
            .to_variant(),
    }
}

/// Writes the files of a case to a new directory named after `index`.
fn write_files(files: &Value, index: usize) -> PathBuf {
    let home = std::env::temp_dir().join(format!(
        "oito2-platform-conformance-{index}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    for (path, content) in members(files) {
        let path = home.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content.as_str().expect("file content")).unwrap();
    }
    home
}

/// What the readers collect for the input of a case.
fn read(input: &Value, platform: Platform, index: usize) -> RawSettings {
    let mut raw = RawSettings::default();
    raw.xdg_current_desktop = text(&input["environment"], "XDG_CURRENT_DESKTOP");
    raw.desktop_session = text(&input["environment"], "DESKTOP_SESSION");
    raw.xdg_session_type = text(&input["environment"], "XDG_SESSION_TYPE");
    raw.gsettings = members(&input["gsettings"])
        .map(|(key, value)| (key.clone(), setting(value)))
        .collect();
    let home = write_files(&input["files"], index);
    raw.config = crate::config::read_config(&home);
    let _ = std::fs::remove_dir_all(home);

    let reported = &input["platform"];
    let accent = text(reported, "accentColor");
    let reduce_motion = reported["reduceMotion"].as_bool();
    if platform.is_linux() && platform.is_desktop_native() {
        let keys: HashMap<String, glib::Variant> = members(&input["portal"])
            .map(|(key, value)| (key.clone(), variant(value)))
            .collect();
        let namespaces = HashMap::from([(portal::APPEARANCE.to_owned(), keys)]);
        portal::appearance_of(&(namespaces,).to_variant()).apply(&mut raw);
        // On native Linux the platform values are the toolkit's: its scheme
        // and text scale don't count, and only a request for reduced motion is
        // an answer.
        raw.toolkit_accent = accent;
        if reduce_motion == Some(true) {
            raw.system_reduce_motion = reduce_motion;
        }
    } else {
        raw.system_accent = accent;
        raw.system_reduce_motion = reduce_motion;
        raw.color_scheme = match reported["colorScheme"].as_str() {
            Some("dark") => Some(ColorScheme::Dark),
            Some("light") => Some(ColorScheme::Light),
            other => {
                assert_eq!(other, None, "unknown color scheme");
                None
            }
        };
        raw.system_text_scale_factor = reported["textScaleFactor"].as_f64();
    }
    if reported["highContrast"] == true {
        raw.system_high_contrast = true;
    }
    raw
}

/// The settings as the vectors write them.
fn as_expected(settings: &SystemSettings) -> Value {
    let names = |buttons: &[WindowButton]| -> Vec<&str> {
        buttons.iter().map(|button| button.as_str()).collect()
    };
    json!({
        "desktopEnvironment": settings.desktop_environment.map(|desktop| desktop.as_str()),
        "windowControlStyle": settings.window_control_style.as_str(),
        "windowButtonLayout": {
            "leading": names(&settings.window_button_layout.leading),
            "trailing": names(&settings.window_button_layout.trailing),
        },
        "accentColor": settings.accent_color,
        "colorScheme": settings.color_scheme.map(|scheme| scheme.as_str()),
        "highContrast": settings.high_contrast,
        "reduceMotion": settings.reduce_motion,
        "textScaleFactor": settings.text_scale_factor,
        "cursorSize": settings.cursor_size,
        "roundness": settings.roundness.map(|roundness| roundness.as_str()),
        "density": settings.density.map(|density| density.as_str()),
    })
}

#[test]
fn system_settings() {
    let suite: Value = serde_json::from_str(include_str!(
        "../../tests/vectors/platform/system-settings.json"
    ))
    .expect("valid JSON");
    assert_eq!(suite["suite"], "platform/system-settings");
    let cases = suite["cases"].as_array().expect("cases");
    assert_eq!(cases.len(), 108);
    for (index, case) in cases.iter().enumerate() {
        let input = &case["input"];
        let os = OperatingSystem::from_name(input["os"].as_str().expect("os")).expect("known os");
        let platform = Platform::new(os, input["isWeb"].as_bool().expect("isWeb"));
        let settings = SystemSettings::compose(&read(input, platform, index), platform);
        assert_eq!(as_expected(&settings), case["expected"], "{}", case["name"]);
    }
}
