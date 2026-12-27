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

//! An sRGB color and its hexadecimal form.

use core::fmt;

/// The halves of an 8-bit level between 0 and 1.
const HALF_LEVELS: f64 = 510.0;

/// How far from a half of an 8-bit level, in halves, a channel computed as
/// `f32` can end up.
const F32_NOISE: f64 = 1e-3;

/// An sRGB color with channels from 0 to 1.
///
/// The channels keep their full precision, so a color mixed from others is
/// measured as it is; [`Color::to_rgba8`] and [`Color::to_hex`] round them to
/// 8 bits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    /// Red.
    pub r: f64,
    /// Green.
    pub g: f64,
    /// Blue.
    pub b: f64,
    /// Opacity: 0 is transparent, 1 is opaque.
    pub a: f64,
}

impl Color {
    /// Opaque black.
    pub const BLACK: Self = Self::rgb(0.0, 0.0, 0.0);
    /// Opaque white.
    pub const WHITE: Self = Self::rgb(1.0, 1.0, 1.0);

    /// An opaque color from channels between 0 and 1.
    pub const fn rgb(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// An opaque color from 8-bit channels.
    pub fn from_rgb8(r: u8, g: u8, b: u8) -> Self {
        Self::rgb(
            f64::from(r) / 255.0,
            f64::from(g) / 255.0,
            f64::from(b) / 255.0,
        )
    }

    /// A color from the red, green, blue and alpha channels of a toolkit that
    /// stores them as `f32`.
    ///
    /// Widening an `f32` keeps its rounding error, which can turn a channel
    /// halfway between two 8-bit levels, such as the mix of two colors, into
    /// one just below the half, rounded to the wrong level later. A channel
    /// that close to an 8-bit level or to the half between two becomes exactly
    /// that value; any other is widened as it is.
    pub fn from_f32(channels: [f32; 4]) -> Self {
        let [r, g, b, a] = channels.map(|channel| {
            let channel = f64::from(channel);
            let halves = channel * HALF_LEVELS;
            let nearest = halves.round();
            if (halves - nearest).abs() < F32_NOISE {
                nearest / HALF_LEVELS
            } else {
                channel
            }
        });
        Self { r, g, b, a }
    }

    /// The red, green, blue and alpha channels as `f32`, for a toolkit that
    /// stores them so.
    pub fn to_f32(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a].map(|channel| channel as f32)
    }

    /// Parses `#RRGGBB` or `#RRGGBBAA`, in upper or lower case. Any other
    /// string gives `None`.
    pub fn from_hex(hex: &str) -> Option<Self> {
        let digits = hex.strip_prefix('#')?;
        if !matches!(digits.len(), 6 | 8) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let channel = |index: usize| u8::from_str_radix(digits.get(index..index + 2)?, 16).ok();
        let color = Self::from_rgb8(channel(0)?, channel(2)?, channel(4)?);
        if digits.len() == 6 {
            return Some(color);
        }
        Some(Self {
            a: f64::from(channel(6)?) / 255.0,
            ..color
        })
    }

    /// The red, green, blue and alpha channels rounded to 8 bits, half away
    /// from zero. Channels outside 0 to 1 are clamped.
    pub fn to_rgba8(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
            .map(|channel| (channel * 255.0).round().clamp(0.0, 255.0) as u8)
    }

    /// The color in upper case, as `#RRGGBB` when it is opaque after rounding
    /// and as `#RRGGBBAA` otherwise.
    pub fn to_hex(self) -> String {
        let [r, g, b, a] = self.to_rgba8();
        if a == u8::MAX {
            format!("#{r:02X}{g:02X}{b:02X}")
        } else {
            format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trips() {
        for hex in ["#008CFF", "#000000", "#FFFFFF", "#00000000", "#12C6EE80"] {
            assert_eq!(Color::from_hex(hex).unwrap().to_hex(), hex);
        }
        assert_eq!(Color::from_hex("#008cff").unwrap().to_hex(), "#008CFF");
        assert_eq!(Color::from_hex("#008CFFFF").unwrap().to_hex(), "#008CFF");
    }

    #[test]
    fn other_strings_are_not_colors() {
        for text in [
            "", "#", "008CFF", "#08F", "#008CFG", "#+08CFF", "#008CFF0", "#é08CF",
        ] {
            assert_eq!(Color::from_hex(text), None, "{text}");
        }
    }

    #[test]
    fn f32_channels_keep_the_halves_between_levels() {
        for level in 0..=u8::MAX {
            let channel = f32::from(level) / 255.0;
            let color = Color::from_f32([channel; 4]);
            assert_eq!(color.to_rgba8(), [level; 4]);
            assert_eq!(color.to_f32(), [channel; 4]);
        }
        for level in 0..u8::MAX {
            // The mix of two neighbor levels, computed as f32.
            let channel = (f32::from(level) / 255.0 + f32::from(level + 1) / 255.0) / 2.0;
            assert_eq!(Color::from_f32([channel; 4]).to_rgba8(), [level + 1; 4]);
        }
        // A channel that isn't on a half is only widened.
        let color = Color::from_f32([0.3337, 0.1234, 0.0, 1.0]);
        assert_eq!(
            (color.r, color.g),
            (f64::from(0.3337_f32), f64::from(0.1234_f32))
        );
    }

    #[test]
    fn channels_round_half_away_from_zero_and_clamp() {
        let color = Color {
            r: 0.5,
            g: -1.0,
            b: 2.0,
            a: 1.0,
        };
        assert_eq!(color.to_rgba8(), [128, 0, 255, 255]);
    }
}
