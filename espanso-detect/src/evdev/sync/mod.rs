/*
 * This file is part of espanso.
 *
 * Copyright (C) 2019-2021 Federico Terzi
 *
 * espanso is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * espanso is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with espanso.  If not, see <https://www.gnu.org/licenses/>.
 */

use log::warn;

use super::{device::Device, ffi::get_modifiers_flags};

// Flags of get_modifiers_flags (keep in sync with native.h) and their evdev keys
const MODIFIER_KEYS: [(i32, u32); 8] = [
    (1 << 0, 29),  // KEY_LEFTCTRL
    (1 << 1, 97),  // KEY_RIGHTCTRL
    (1 << 2, 56),  // KEY_LEFTALT
    (1 << 3, 100), // KEY_RIGHTALT
    (1 << 4, 42),  // KEY_LEFTSHIFT
    (1 << 5, 54),  // KEY_RIGHTSHIFT
    (1 << 6, 125), // KEY_LEFTMETA
    (1 << 7, 126), // KEY_RIGHTMETA
];
const LOCK_KEYS: [(i32, u32); 2] = [
    (1 << 8, 58), // KEY_CAPSLOCK
    (1 << 9, 69), // KEY_NUMLOCK
];

// Read from the device itself rather than from the display server, which on
// Wayland only tells a focused window, so a window would have to steal focus.
pub fn get_device_modifiers_flags(device: &Device) -> Option<i32> {
    let flags = unsafe { get_modifiers_flags(device.get_raw_fd()) };
    if flags < 0 {
        warn!(
            "unable to query the modifier status of {}",
            device.get_path()
        );
        return None;
    }
    Some(flags)
}

// The modifier keys held down on a device, to be pressed on that device only
pub fn held_modifier_keys(flags: i32) -> Vec<u32> {
    keys_of(flags, &MODIFIER_KEYS)
}

// Locks are shared by all devices, but only keyboards have LEDs showing them;
// None if no device could be queried
pub fn active_lock_keys(devices_flags: &[Option<i32>]) -> Option<Vec<u32>> {
    let flags = devices_flags
        .iter()
        .flatten()
        .fold(None, |acc, flags| Some(acc.unwrap_or(0) | flags))?;
    Some(keys_of(flags, &LOCK_KEYS))
}

fn keys_of(flags: i32, table: &[(i32, u32)]) -> Vec<u32> {
    table
        .iter()
        .filter(|(flag, _)| flags & flag != 0)
        .map(|(_, key)| *key)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_modifier_keys_keeps_left_and_right_apart() {
        assert_eq!(held_modifier_keys(1 << 1 | 1 << 4 | 1 << 8), vec![97, 42]);
    }

    #[test]
    fn active_lock_keys_combines_the_queried_devices() {
        assert_eq!(
            active_lock_keys(&[Some(1 << 4), None, Some(1 << 8 | 1 << 9)]),
            Some(vec![58, 69])
        );
        assert_eq!(active_lock_keys(&[Some(1 << 4)]), Some(vec![]));
    }

    #[test]
    fn active_lock_keys_is_none_if_no_device_could_be_queried() {
        assert_eq!(active_lock_keys(&[None, None]), None);
    }
}
