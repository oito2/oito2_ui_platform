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

//! Prints what this machine's settings stores hold and the system settings
//! composed from them. With the `watch` feature, prints them again after each
//! change until interrupted:
//! `cargo run -p oito2_ui_platform --example print_settings --features watch`.

use oito2_ui_platform::{Platform, RawSettings, SystemSettings};

/// Prints `raw` and the settings composed from it.
fn print(raw: &RawSettings) {
    println!("RawSettings:\n{raw:#?}\n");
    let settings = SystemSettings::compose(raw, Platform::current());
    println!("SystemSettings:\n{settings:#?}");
}

#[cfg(not(feature = "watch"))]
fn main() {
    print(&oito2_ui_platform::read_raw_settings());
}

#[cfg(feature = "watch")]
fn main() {
    // The first callback brings the current settings.
    match oito2_ui_platform::watch(|raw| {
        print(raw);
        println!("\nWatching for changes; press Ctrl+C to stop.\n");
    }) {
        Ok(_watcher) => loop {
            std::thread::park();
        },
        Err(error) => eprintln!("cannot watch the settings: {error}"),
    }
}
