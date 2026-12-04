// Copyright (C) 2024-2025  Rafael Carvalho <contact@rafaelrc.com>

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License version 3 as published by
// the Free Software Foundation.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

// SPDX-License-Identifier: GPL-3.0-only

use std::error::Error;

pub mod dbus;
pub mod dry;
pub mod wayland;

pub trait IdleInhibitor {
    /// Inhibit Idle, does nothing if idle is already inhibited
    fn inhibit(&mut self) -> Result<(), Box<dyn Error>>;

    /// Uninhibit Idle, does nothing if idle is not inhibited
    fn uninhibit(&mut self) -> Result<(), Box<dyn Error>>;

    fn set_inhibit_idle(&mut self, should_inhibit_idle: bool) -> Result<(), Box<dyn Error>> {
        if should_inhibit_idle {
            self.inhibit()
        } else {
            self.uninhibit()
        }
    }

    /// Tell the backend that the org.freedesktop.ScreenSaver name changed owner.
    ///
    /// D-Bus inhibit cookies belong to the service process that issued them,
    /// so a backend holding a cookie has to take a new one when that process
    /// is replaced. Backends that do not use the ScreenSaver service ignore
    /// this notification.
    fn screensaver_owner_changed(&mut self, _has_owner: bool) -> Result<(), Box<dyn Error>> {
        Ok(())
    }
}
