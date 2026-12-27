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

//! The corner roundness and the interface density a desktop asks for.

use core::fmt;

/// How rounded the corners of the interface are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum Roundness {
    /// Fully rounded corners.
    Round,
    /// Slightly rounded corners.
    SlightlyRound,
    /// Nearly square corners.
    Square,
}

impl Roundness {
    /// Every roundness, from the most rounded to the least.
    pub const ALL: [Self; 3] = [Self::Round, Self::SlightlyRound, Self::Square];

    /// The name in the specification: `round`, `slightlyRound` or `square`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Round => "round",
            Self::SlightlyRound => "slightlyRound",
            Self::Square => "square",
        }
    }

    /// The roundness with the `name` of [`Self::as_str`], or `None` for any
    /// other string.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|roundness| roundness.as_str() == name)
    }
}

impl fmt::Display for Roundness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How much space the interface leaves around and between its elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Density {
    /// Less space than usual.
    Compact,
    /// The usual space.
    Standard,
    /// More space than usual.
    Spacious,
}

impl Density {
    /// Every density, from the tightest to the loosest.
    pub const ALL: [Self; 3] = [Self::Compact, Self::Standard, Self::Spacious];

    /// The lowercase name: `compact`, `standard` or `spacious`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Standard => "standard",
            Self::Spacious => "spacious",
        }
    }

    /// The density with the lowercase `name` of [`Self::as_str`], or `None`
    /// for any other string.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|density| density.as_str() == name)
    }
}

impl fmt::Display for Density {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for roundness in Roundness::ALL {
            assert_eq!(Roundness::from_name(roundness.as_str()), Some(roundness));
        }
        for density in Density::ALL {
            assert_eq!(Density::from_name(density.as_str()), Some(density));
        }
        assert_eq!(Roundness::from_name("slightlyround"), None);
        assert_eq!(Density::from_name("Compact"), None);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serializes_with_the_names() {
        for roundness in Roundness::ALL {
            let json = serde_json::to_value(roundness).unwrap();
            assert_eq!(json, roundness.as_str());
            assert_eq!(
                serde_json::from_value::<Roundness>(json).unwrap(),
                roundness
            );
        }
        for density in Density::ALL {
            let json = serde_json::to_value(density).unwrap();
            assert_eq!(json, density.as_str());
            assert_eq!(serde_json::from_value::<Density>(json).unwrap(), density);
        }
    }
}
