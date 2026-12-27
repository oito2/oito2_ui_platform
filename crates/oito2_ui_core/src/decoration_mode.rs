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

//! Who draws the title bar and the borders of a window: the app or the
//! system.

use core::fmt;

use crate::{DesktopEnvironment, Platform};

/// The decoration an app asks for. [`DecorationMode::resolve`] turns it into
/// the one its window gets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum DecorationMode {
    /// The decoration the other apps of the desktop have.
    #[default]
    Auto,
    /// The app draws the title bar and the borders.
    ClientSide,
    /// The system draws the title bar and the borders.
    ServerSide,
}

impl DecorationMode {
    /// Every mode, in declaration order.
    pub const ALL: [Self; 3] = [Self::Auto, Self::ClientSide, Self::ServerSide];

    /// The name in the specification: `auto`, `clientSide` or `serverSide`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::ClientSide => "clientSide",
            Self::ServerSide => "serverSide",
        }
    }

    /// The mode with the `name` of [`Self::as_str`], or `None` for any other
    /// string.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.as_str() == name)
    }

    /// The decoration of a window on `platform`, with the Linux desktop
    /// `desktop_environment`.
    ///
    /// `ClientSide` and `ServerSide` give themselves everywhere. `Auto` gives
    /// the client side outside native Linux and on GNOME, COSMIC, KDE Plasma,
    /// Budgie and Pantheon, whose own apps draw their title bars. It gives
    /// the server side on every other Linux desktop, and when the desktop is
    /// unknown or `None`.
    pub fn resolve(
        self,
        platform: Platform,
        desktop_environment: Option<DesktopEnvironment>,
    ) -> Decoration {
        match self {
            Self::ClientSide => return Decoration::ClientSide,
            Self::ServerSide => return Decoration::ServerSide,
            Self::Auto => {}
        }
        if !(platform.is_linux() && platform.is_desktop_native()) {
            return Decoration::ClientSide;
        }
        match desktop_environment {
            Some(
                DesktopEnvironment::Gnome
                | DesktopEnvironment::Cosmic
                | DesktopEnvironment::Kde
                | DesktopEnvironment::Budgie
                | DesktopEnvironment::Pantheon,
            ) => Decoration::ClientSide,
            _ => Decoration::ServerSide,
        }
    }
}

impl fmt::Display for DecorationMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The decoration a window has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum Decoration {
    /// The app draws the title bar, with the window buttons, and the borders.
    ClientSide,
    /// The system draws the title bar and the borders; the app's title bar is
    /// a plain toolbar without window buttons.
    ServerSide,
}

impl Decoration {
    /// The name in the specification: `clientSide` or `serverSide`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ClientSide => "clientSide",
            Self::ServerSide => "serverSide",
        }
    }
}

impl fmt::Display for Decoration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OperatingSystem;

    /// The desktops, and the absence of one, for a window on native Linux.
    fn desktops() -> impl Iterator<Item = Option<DesktopEnvironment>> {
        DesktopEnvironment::ALL.into_iter().map(Some).chain([None])
    }

    #[test]
    fn an_explicit_mode_gives_itself_everywhere() {
        for os in OperatingSystem::ALL {
            for is_web in [false, true] {
                for desktop in desktops() {
                    let platform = Platform::new(os, is_web);
                    assert_eq!(
                        DecorationMode::ClientSide.resolve(platform, desktop),
                        Decoration::ClientSide
                    );
                    assert_eq!(
                        DecorationMode::ServerSide.resolve(platform, desktop),
                        Decoration::ServerSide
                    );
                }
            }
        }
    }

    #[test]
    fn auto_is_client_side_outside_native_linux() {
        for os in OperatingSystem::ALL {
            for is_web in [false, true] {
                let platform = Platform::new(os, is_web);
                if platform.is_linux() && !is_web {
                    continue;
                }
                for desktop in desktops() {
                    assert_eq!(
                        DecorationMode::Auto.resolve(platform, desktop),
                        Decoration::ClientSide,
                        "{platform:?} {desktop:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn auto_follows_the_linux_desktop() {
        let linux = Platform::new(OperatingSystem::Linux, false);
        for desktop in desktops() {
            let name = desktop.map(DesktopEnvironment::as_str);
            let expected = match name {
                Some("gnome" | "cosmic" | "kde" | "budgie" | "pantheon") => Decoration::ClientSide,
                _ => Decoration::ServerSide,
            };
            assert_eq!(
                DecorationMode::Auto.resolve(linux, desktop),
                expected,
                "{name:?}"
            );
        }
    }

    #[test]
    fn auto_is_the_default_and_names_round_trip() {
        assert_eq!(DecorationMode::default(), DecorationMode::Auto);
        for mode in DecorationMode::ALL {
            assert_eq!(DecorationMode::from_name(mode.as_str()), Some(mode));
        }
        assert_eq!(DecorationMode::from_name("native"), None);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serializes_with_the_names() {
        for mode in DecorationMode::ALL {
            let json = serde_json::to_value(mode).unwrap();
            assert_eq!(json, mode.as_str());
            assert_eq!(
                serde_json::from_value::<DecorationMode>(json).unwrap(),
                mode
            );
        }
        for decoration in [Decoration::ClientSide, Decoration::ServerSide] {
            let json = serde_json::to_value(decoration).unwrap();
            assert_eq!(json, decoration.as_str());
            assert_eq!(
                serde_json::from_value::<Decoration>(json).unwrap(),
                decoration
            );
        }
    }
}
