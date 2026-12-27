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

//! Contrast between colors: the WCAG 2 ratio, the text color for a background
//! and the search that moves a color until it reaches a ratio.
//!
//! ```
//! use oito2_ui_core::{Color, contrast};
//!
//! // The blue accent, darkened until white text reads on it.
//! let accent = Color::from_rgb8(0x00, 0x8C, 0xFF);
//! let fill = contrast::ensure(accent, &[Color::WHITE], 4.5);
//! assert_eq!(fill.to_hex(), "#0077D9");
//! ```

use crate::Color;

/// The highest contrast ratio, black against white.
const MAX_RATIO: f64 = 21.0;

/// How many lightness steps [`ensure`] tries in each direction.
const LIGHTNESS_STEPS: i32 = 200;

/// The size of a lightness step of [`ensure`].
const LIGHTNESS_STEP: f64 = 0.005;

/// The relative luminance of `color`, from 0 (black) to 1 (white). The alpha
/// channel is ignored.
pub fn luminance(color: Color) -> f64 {
    let linear = |channel: f64| {
        if channel <= 0.03928 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// The contrast ratio of two colors, from 1 (the same luminance) to 21 (black
/// against white). The alpha channels are ignored.
pub fn ratio(a: Color, b: Color) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The lowest contrast ratio of `color` against any of `backgrounds`, or 21
/// when there are none.
pub fn min_ratio(color: Color, backgrounds: &[Color]) -> f64 {
    backgrounds
        .iter()
        .map(|background| ratio(color, *background))
        .fold(MAX_RATIO, f64::min)
}

/// Black or white, whichever contrasts more with `background`; black on a
/// tie.
pub fn foreground_for(background: Color) -> Color {
    black_or_white(&[background])
}

/// The color closest to `color`, in HSL lightness, that has at least the
/// contrast ratio `target` against every one of `backgrounds`.
///
/// A `color` that already reaches the target is returned unchanged. Otherwise
/// the lightness moves in steps of 0.5 %, the darker candidate first, keeping
/// the hue, the saturation and the alpha; the result has 8-bit channels. When
/// no lightness reaches the target, the result is opaque black or white,
/// whichever contrasts more.
pub fn ensure(color: Color, backgrounds: &[Color], target: f64) -> Color {
    let reaches = |candidate: &Color| min_ratio(*candidate, backgrounds) >= target;
    if reaches(&color) {
        return color;
    }
    let hsl = Hsl::from_color(color);
    (1..=LIGHTNESS_STEPS)
        .flat_map(|step| [-step, step])
        .map(|offset| hsl.lightness + f64::from(offset) * LIGHTNESS_STEP)
        .filter(|lightness| (0.0..=1.0).contains(lightness))
        .map(|lightness| Color {
            a: color.a,
            ..Hsl { lightness, ..hsl }.to_color()
        })
        .find(reaches)
        .unwrap_or_else(|| black_or_white(backgrounds))
}

/// Black or white, whichever has the higher [`min_ratio`]; black on a tie.
fn black_or_white(backgrounds: &[Color]) -> Color {
    if min_ratio(Color::BLACK, backgrounds) >= min_ratio(Color::WHITE, backgrounds) {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

/// A color as hue (degrees from 0 to 360), saturation and lightness (0 to 1).
#[derive(Clone, Copy)]
struct Hsl {
    hue: f64,
    saturation: f64,
    lightness: f64,
}

impl Hsl {
    /// Converts the 8-bit channels of `color`.
    fn from_color(color: Color) -> Self {
        let [r, g, b, _] = color.to_rgba8().map(|channel| f64::from(channel) / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let lightness = (max + min) / 2.0;
        let (hue, saturation) = if delta == 0.0 {
            (0.0, 0.0)
        } else {
            let sector = if max == r {
                ((g - b) / delta).rem_euclid(6.0)
            } else if max == g {
                (b - r) / delta + 2.0
            } else {
                (r - g) / delta + 4.0
            };
            let saturation = delta / (1.0 - (2.0 * lightness - 1.0).abs());
            (60.0 * sector, saturation.clamp(0.0, 1.0))
        };
        Self {
            hue,
            saturation,
            lightness,
        }
    }

    /// Converts to an opaque color with 8-bit channels.
    fn to_color(self) -> Color {
        let chroma = (1.0 - (2.0 * self.lightness - 1.0).abs()) * self.saturation;
        let second = chroma * (1.0 - ((self.hue / 60.0) % 2.0 - 1.0).abs());
        let base = self.lightness - chroma / 2.0;
        let (r, g, b) = match self.hue {
            hue if hue < 60.0 => (chroma, second, 0.0),
            hue if hue < 120.0 => (second, chroma, 0.0),
            hue if hue < 180.0 => (0.0, chroma, second),
            hue if hue < 240.0 => (0.0, second, chroma),
            hue if hue < 300.0 => (second, 0.0, chroma),
            _ => (chroma, 0.0, second),
        };
        let [r, g, b, _] = Color::rgb(r + base, g + base, b + base).to_rgba8();
        Color::from_rgb8(r, g, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_backgrounds_every_color_reaches_the_target() {
        let color = Color::from_rgb8(1, 2, 3);
        assert_eq!(min_ratio(color, &[]), 21.0);
        assert_eq!(ensure(color, &[], 21.0), color);
    }

    #[test]
    fn a_color_that_reaches_the_target_keeps_its_precision() {
        let color = Color::rgb(0.1234, 0.0567, 0.0891);
        assert_eq!(ensure(color, &[Color::WHITE], 4.5), color);
    }

    #[test]
    fn an_adjusted_color_keeps_its_alpha() {
        let color = Color {
            a: 0.5,
            ..Color::from_rgb8(0x00, 0x8C, 0xFF)
        };
        let adjusted = ensure(color, &[Color::WHITE], 4.5);
        assert_eq!(adjusted.a, 0.5);
        assert_eq!(adjusted.to_rgba8()[..3], [0x00, 0x77, 0xD9]);
    }

    #[test]
    fn an_impossible_target_gives_opaque_black_or_white() {
        let faint = Color {
            a: 0.5,
            ..Color::from_rgb8(0x80, 0x80, 0x80)
        };
        let light = Color::from_rgb8(0xF5, 0xF7, 0xF8);
        let dark = Color::from_rgb8(0x20, 0x24, 0x28);
        assert_eq!(ensure(faint, &[light], 21.0), Color::BLACK);
        assert_eq!(ensure(faint, &[dark], 21.0), Color::WHITE);
    }

    #[test]
    fn the_ratio_ignores_the_alpha() {
        let clear = Color {
            a: 0.0,
            ..Color::BLACK
        };
        assert_eq!(
            ratio(clear, Color::WHITE),
            ratio(Color::BLACK, Color::WHITE)
        );
    }
}
