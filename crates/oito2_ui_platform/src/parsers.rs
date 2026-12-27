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

//! Extracts values from the desktop configuration files, like the Dart
//! `Oito2ConfigParsers`.

/// Returns the value of `key` in the INI `group` of `content`, with surrounding spaces
/// trimmed, or `None` when the group or key is missing. Lines starting with `#` or `;`
/// are comments; KDE's nested groups such as `[Windows][Rules]` are named
/// `Windows][Rules`.
pub fn ini_value(content: &str, group: &str, key: &str) -> Option<String> {
    let mut current: Option<&str> = None;
    for raw in content.split('\n') {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.len() >= 2 && line.starts_with('[') && line.ends_with(']') {
            current = line.get(1..line.len() - 1);
            continue;
        }
        if current != Some(group) {
            continue;
        }
        let Some(separator) = line.find('=') else {
            continue;
        };
        if separator == 0 {
            continue;
        }
        if line[..separator].trim() == key {
            return Some(line[separator + 1..].trim().to_owned());
        }
    }
    None
}

/// Returns the `value` attribute of the xfconf `<property name="…">` element called
/// `name`, with XML entities unescaped, or `None` when there is none. The attributes may
/// be on lines of their own and the value may contain `>`.
pub fn xfconf_property(content: &str, name: &str) -> Option<String> {
    let name = format!("name=\"{name}\"");
    content.split("<property").skip(1).find_map(|element| {
        let attributes = element.trim_start();
        if attributes.len() == element.len() {
            return None;
        }
        value_attribute(attributes.strip_prefix(&name)?).map(unescape_xml)
    })
}

/// The text of the first `value` attribute that starts before the tag's end, as written.
fn value_attribute(attributes: &str) -> Option<&str> {
    const START: &str = "value=\"";
    let end = attributes.find('>').unwrap_or(attributes.len());
    let (position, _) = attributes[..end]
        .match_indices(START)
        .find(|(position, _)| attributes[..*position].ends_with(char::is_whitespace))?;
    let value = &attributes[position + START.len()..];
    value.find('"').map(|close| &value[..close])
}

/// Parses a COSMIC boolean setting file: `true` or `false`, ignoring surrounding space.
pub fn cosmic_bool(content: &str) -> Option<bool> {
    match content.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Parses a COSMIC optional integer setting file, such as `Some(48)` or a bare
/// `48`, ignoring surrounding space; `None` for `None` or any other content.
pub fn cosmic_optional_int(content: &str) -> Option<i64> {
    let value = content.trim();
    let number = value
        .strip_prefix("Some(")
        .and_then(|rest| rest.strip_suffix(')'))
        .map_or(value, str::trim);
    if number.starts_with('+') {
        return None;
    }
    number.parse().ok()
}

/// Returns the first number of `radius_m` in a COSMIC `corner_radii` file, such as `16.0`
/// for `radius_m: (16.0, 16.0, 16.0, 16.0)`, as written, or `None` without one. The
/// values may be between parentheses or brackets.
pub fn cosmic_radius_m(content: &str) -> Option<String> {
    const FIELD: &str = "radius_m";
    content.match_indices(FIELD).find_map(|(position, _)| {
        let values = content[position + FIELD.len()..]
            .trim_start()
            .strip_prefix(':')?
            .trim_start()
            .strip_prefix(['(', '['])?
            .trim_start();
        leading_number(values).map(str::to_owned)
    })
}

/// The decimal number `text` starts with: an optional minus sign, digits and an optional
/// fraction.
fn leading_number(text: &str) -> Option<&str> {
    let digits = |from: usize| text[from..].bytes().take_while(u8::is_ascii_digit).count();
    let sign = usize::from(text.starts_with('-'));
    let whole = digits(sign);
    if whole == 0 {
        return None;
    }
    let mut end = sign + whole;
    if text[end..].starts_with('.') {
        match digits(end + 1) {
            0 => {}
            fraction => end += 1 + fraction,
        }
    }
    Some(&text[..end])
}

/// Parses a KDE `r,g,b` color into `#RRGGBB`, or `None` unless it has three components
/// from 0 to 255.
pub fn kde_color(value: &str) -> Option<String> {
    let parts: Vec<u8> = value
        .split(',')
        .map(|part| part.trim().parse::<u8>())
        .collect::<Result<_, _>>()
        .ok()?;
    match parts.as_slice() {
        [r, g, b] => Some(format!("#{r:02X}{g:02X}{b:02X}")),
        _ => None,
    }
}

fn unescape_xml(value: &str) -> String {
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    const KWINRC: &str = "# KWin settings
[Desktops]
Number=4

[org.kde.kdecoration2]
BorderSize=Normal
ButtonsOnLeft = XIA
ButtonsOnRight=M
library=org.kde.breeze

[Windows][Rules]
ButtonsOnLeft=ignored
";

    const XFWM: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<channel name="xfwm4" version="1.0">
  <property name="general" type="empty">
    <property name="box_move" type="bool" value="false"/>
    <property name="button_layout" type="string" value="CHM|O"/>
    <property name="title_font" type="string" value="Sans &amp; Serif Bold 9"/>
  </property>
</channel>
"#;

    #[test]
    fn ini_reads_a_key_in_its_group_and_trims_spaces() {
        let group = "org.kde.kdecoration2";
        assert_eq!(
            ini_value(KWINRC, group, "ButtonsOnLeft").as_deref(),
            Some("XIA")
        );
        assert_eq!(
            ini_value(KWINRC, group, "ButtonsOnRight").as_deref(),
            Some("M")
        );
    }

    #[test]
    fn ini_keeps_groups_apart_and_supports_nested_kde_groups() {
        assert_eq!(
            ini_value(KWINRC, "Desktops", "Number").as_deref(),
            Some("4")
        );
        assert_eq!(
            ini_value(KWINRC, "Windows][Rules", "ButtonsOnLeft").as_deref(),
            Some("ignored")
        );
    }

    #[test]
    fn ini_returns_none_for_missing_groups_keys_and_comments() {
        assert_eq!(ini_value(KWINRC, "Nope", "Number"), None);
        assert_eq!(ini_value(KWINRC, "Desktops", "Missing"), None);
        assert_eq!(ini_value("", "Desktops", "Number"), None);
    }

    #[test]
    fn xfconf_reads_unescapes_and_misses() {
        assert_eq!(
            xfconf_property(XFWM, "button_layout").as_deref(),
            Some("CHM|O")
        );
        assert_eq!(
            xfconf_property(XFWM, "title_font").as_deref(),
            Some("Sans & Serif Bold 9")
        );
        assert_eq!(xfconf_property(XFWM, "missing"), None);
        // A property without a value (a group) is skipped.
        assert_eq!(xfconf_property(XFWM, "general"), None);
    }

    #[test]
    fn xfconf_reads_values_with_a_greater_than_sign() {
        let content = r#"<property name="button_layout" type="string" value="CHM>|O"/>"#;
        assert_eq!(
            xfconf_property(content, "button_layout").as_deref(),
            Some("CHM>|O")
        );
    }

    #[test]
    fn xfconf_reads_attributes_on_lines_of_their_own() {
        let content = "<property\n\tname=\"DPI\"\n\ttype=\"int\"\n\tvalue=\"120\"\n/>";
        assert_eq!(xfconf_property(content, "DPI").as_deref(), Some("120"));
    }

    #[test]
    fn xfconf_reads_only_the_value_of_the_named_element() {
        // The group has no value, and the next element's value isn't its own.
        let content = r#"<property name="DPI" type="empty"><property name="x" value="1"/></property>
            <property name="DPI" old-value="2" value="3"/>"#;
        assert_eq!(xfconf_property(content, "DPI").as_deref(), Some("3"));
        assert_eq!(
            xfconf_property(r#"<property name="DPI" value="3"#, "DPI"),
            None
        );
        assert_eq!(
            xfconf_property(r#"<propertyname="DPI" value="3"/>"#, "DPI"),
            None
        );
    }

    #[test]
    fn cosmic_radius_m_reads_the_first_number() {
        let theme = "(\n    radius_0: (0.0, 0.0, 0.0, 0.0),\n    radius_s: (8.0, 8.0, 8.0, 8.0),\n    radius_m: (16.0, 16.0, 16.0, 16.0),\n    radius_l: (32.0, 32.0, 32.0, 32.0),\n)";
        assert_eq!(cosmic_radius_m(theme).as_deref(), Some("16.0"));
        for (content, radius) in [
            ("radius_m:[8,8,8,8]", Some("8")),
            ("radius_m : ( 2.5 , 1.0)", Some("2.5")),
            ("radius_m: (-1.0)", Some("-1.0")),
            ("radius_m: (4.)", Some("4")),
            ("radius_m: (x), radius_m: (8.0)", Some("8.0")),
            ("radius_m: 16.0", None),
            ("radius_m: ()", None),
            ("radius_s: (8.0)", None),
            ("", None),
        ] {
            assert_eq!(cosmic_radius_m(content).as_deref(), radius, "{content}");
        }
    }

    #[test]
    fn cosmic_bool_parses_true_and_false_only() {
        assert_eq!(cosmic_bool("true\n"), Some(true));
        assert_eq!(cosmic_bool(" false "), Some(false));
        assert_eq!(cosmic_bool("maybe"), None);
    }

    #[test]
    fn cosmic_optional_int_parses_some_and_bare_numbers() {
        assert_eq!(cosmic_optional_int("Some(48)"), Some(48));
        assert_eq!(cosmic_optional_int(" Some( -1 ) \n"), Some(-1));
        assert_eq!(cosmic_optional_int("32\n"), Some(32));
        assert_eq!(cosmic_optional_int("None"), None);
        assert_eq!(cosmic_optional_int("Some(x)"), None);
        assert_eq!(cosmic_optional_int("Some(1"), None);
        assert_eq!(cosmic_optional_int(""), None);
    }

    #[test]
    fn kde_color_parses_rgb_triples() {
        assert_eq!(kde_color("61,174,233").as_deref(), Some("#3DAEE9"));
        assert_eq!(kde_color(" 1, 2, 3 ").as_deref(), Some("#010203"));
        assert_eq!(kde_color("256,0,0"), None);
        assert_eq!(kde_color("1,2"), None);
        assert_eq!(kde_color("red"), None);
    }
}
