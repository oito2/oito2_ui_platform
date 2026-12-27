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

//! Runs the conformance vectors of the OITO2 UI specification in
//! `tests/vectors/`: every case gives its expected result.

use oito2_ui_core::{
    Color, DesktopEnvironment, OperatingSystem, Platform, SystemSettings, WindowButton,
    WindowButtonLayout, WindowControlStyle, contrast,
};
use serde_json::Value;

/// Runs `check` with the input and the expected value of every case of a
/// suite, after checking the suite's name and number of cases.
macro_rules! run_suite {
    ($suite:literal, $count:literal, $check:expr) => {{
        let suite = parse(include_str!(concat!("vectors/", $suite, ".json")));
        assert_eq!(suite["suite"], $suite);
        let cases = suite["cases"].as_array().expect("cases");
        assert_eq!(cases.len(), $count, "cases of {}", $suite);
        let check: fn(&Value, &Value) = $check;
        for case in cases {
            check(&case["input"], &case["expected"]);
        }
    }};
}

/// A JSON file, parsed.
fn parse(json: &str) -> Value {
    serde_json::from_str(json).expect("valid JSON")
}

/// A string field of `case`, or `None` when it is null.
fn text<'a>(case: &'a Value, key: &str) -> Option<&'a str> {
    case[key].as_str()
}

/// A required string field of `case`.
fn required<'a>(case: &'a Value, key: &str) -> &'a str {
    text(case, key).expect("string field")
}

/// A required boolean field of `case`.
fn flag(case: &Value, key: &str) -> bool {
    case[key].as_bool().expect("boolean field")
}

/// The platform of a case with `os` and `isWeb`.
fn platform(case: &Value) -> Platform {
    let os = OperatingSystem::from_name(required(case, "os")).expect("known os");
    Platform::new(os, flag(case, "isWeb"))
}

/// The desktop environment of a case, `None` when null.
fn environment(case: &Value) -> Option<DesktopEnvironment> {
    text(case, "desktopEnvironment")
        .map(|name| DesktopEnvironment::from_name(name).expect("known environment"))
}

/// The buttons a JSON array names.
fn buttons(value: &Value) -> Vec<WindowButton> {
    value
        .as_array()
        .expect("button array")
        .iter()
        .map(|name| match name.as_str() {
            Some("minimize") => WindowButton::Minimize,
            Some("maximize") => WindowButton::Maximize,
            _ => {
                assert_eq!(name.as_str(), Some("close"), "unknown button");
                WindowButton::Close
            }
        })
        .collect()
}

/// The layout a JSON object with `leading` and `trailing` describes.
fn layout(value: &Value) -> WindowButtonLayout {
    WindowButtonLayout::new(buttons(&value["leading"]), buttons(&value["trailing"]))
}

/// The color a JSON string holds.
fn color(value: &Value) -> Color {
    value
        .as_str()
        .and_then(Color::from_hex)
        .expect("hexadecimal color")
}

#[test]
fn the_copy_names_its_release() {
    let index = parse(include_str!("vectors/index.json"));
    let source = parse(include_str!("vectors/source.json"));
    let spec = required(&index, "spec");
    assert_eq!(required(&source, "tag"), format!("v{spec}"));
}

#[test]
fn the_crate_has_the_minor_version_of_the_specification() {
    let index = parse(include_str!("vectors/index.json"));
    let minor = |version: &str| {
        let mut parts = version.split('.').map(str::to_owned);
        (parts.next(), parts.next())
    };
    assert_eq!(
        minor(env!("CARGO_PKG_VERSION")),
        minor(required(&index, "spec"))
    );
}

#[test]
fn desktop_environment() {
    run_suite!("platform/desktop-environment", 24, |input, expected| {
        let detected = DesktopEnvironment::detect(
            text(input, "xdgCurrentDesktop"),
            text(input, "desktopSession"),
        );
        assert_eq!(expected, detected.as_str(), "{input}");
    });
}

#[test]
fn platform_flags() {
    run_suite!("platform/platform-flags", 12, |input, expected| {
        let platform = platform(input);
        let flags = serde_json::json!({
            "isDesktopNative": platform.is_desktop_native(),
            "isTouch": platform.is_touch(),
            "isWebTouch": platform.is_web_touch(),
            "usesTouchInput": platform.uses_touch_input(),
            "isLinux": platform.is_linux(),
            "isWindows": platform.is_windows(),
            "isMacOS": platform.is_macos(),
            "isAndroid": platform.is_android(),
            "isIOS": platform.is_ios(),
        });
        assert_eq!(&flags, expected, "{input}");
    });
}

#[test]
fn system_settings_fallback() {
    run_suite!(
        "platform/system-settings-fallback",
        24,
        |input, expected| {
            let settings = SystemSettings::fallback(platform(input), environment(input));
            let actual = serde_json::json!({
                "desktopEnvironment": settings.desktop_environment.map(DesktopEnvironment::as_str),
                "windowControlStyle": settings.window_control_style.as_str(),
                "windowButtonLayout": expected["windowButtonLayout"],
                "accentColor": settings.accent_color,
                "colorScheme": settings.color_scheme.map(|scheme| scheme.as_str()),
                "highContrast": settings.high_contrast,
                "reduceMotion": settings.reduce_motion,
                "textScaleFactor": settings.text_scale_factor,
                "cursorSize": settings.cursor_size,
                "roundness": settings.roundness.map(|roundness| roundness.as_str()),
                "density": settings.density.map(|density| density.as_str()),
            });
            assert_eq!(&actual, expected, "{input}");
            assert_eq!(
                settings.window_button_layout,
                layout(&expected["windowButtonLayout"]),
                "{input}"
            );
        }
    );
}

#[cfg(feature = "serde")]
#[test]
fn system_settings_fallback_as_json() {
    run_suite!(
        "platform/system-settings-fallback",
        24,
        |input, expected| {
            let settings = SystemSettings::fallback(platform(input), environment(input));
            let mut json = serde_json::to_value(&settings).expect("serializable");
            json.as_object_mut().expect("object").remove("platform");
            assert_eq!(&json, expected, "{input}");
        }
    );
}

#[test]
fn button_layout_gnome() {
    run_suite!("window/button-layout-gnome", 10, |input, expected| {
        let parsed = WindowButtonLayout::parse_gnome(required(input, "value"));
        assert_eq!(parsed, layout(expected), "{input}");
    });
}

#[test]
fn button_layout_kde() {
    run_suite!("window/button-layout-kde", 5, |input, expected| {
        let parsed = WindowButtonLayout::parse_kde(
            required(input, "buttonsOnLeft"),
            required(input, "buttonsOnRight"),
        );
        assert_eq!(parsed, layout(expected), "{input}");
    });
}

#[test]
fn button_layout_xfwm() {
    run_suite!("window/button-layout-xfwm", 7, |input, expected| {
        let parsed = WindowButtonLayout::parse_xfwm(required(input, "value"));
        assert_eq!(parsed, layout(expected), "{input}");
    });
}

#[test]
fn button_layout_default() {
    run_suite!("window/button-layout-default", 7, |input, expected| {
        let style = WindowControlStyle::from_name(required(input, "style")).expect("known style");
        assert_eq!(
            WindowButtonLayout::default_for(style),
            layout(expected),
            "{input}"
        );
    });
}

#[test]
fn control_style() {
    run_suite!("window/control-style", 144, |input, expected| {
        let style = WindowControlStyle::resolve(platform(input), environment(input));
        assert_eq!(expected, style.as_str(), "{input}");
    });
}

#[test]
fn contrast_ratio() {
    let suite = parse(include_str!("vectors/color/contrast-ratio.json"));
    assert_eq!(suite["tolerance"].as_f64(), Some(1e-9));
    run_suite!("color/contrast-ratio", 297, |input, expected| {
        let ratio = contrast::ratio(color(&input["a"]), color(&input["b"]));
        let expected = expected.as_f64().expect("number");
        assert!((ratio - expected).abs() <= 1e-9, "{input}: {ratio}");
    });
}

#[test]
fn foreground_for() {
    run_suite!("color/foreground-for", 27, |input, expected| {
        let foreground = contrast::foreground_for(color(&input["background"]));
        assert_eq!(expected, &foreground.to_hex(), "{input}");
    });
}

#[test]
fn contrast_ensure() {
    run_suite!("color/contrast-ensure", 96, |input, expected| {
        let backgrounds: Vec<Color> = input["backgrounds"]
            .as_array()
            .expect("backgrounds")
            .iter()
            .map(color)
            .collect();
        let target = input["target"].as_f64().expect("number");
        let ensured = contrast::ensure(color(&input["color"]), &backgrounds, target);
        assert_eq!(expected, &ensured.to_hex(), "{input}");
    });
}
