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

#ifndef ESPANSO_DETECT_EVDEV_H
#define ESPANSO_DETECT_EVDEV_H

#include <stdint.h>

extern "C" int32_t is_keyboard_or_mouse(int fd);

// Flags returned by get_modifiers_flags
#define MODIFIER_LEFTCTRL (1 << 0)
#define MODIFIER_RIGHTCTRL (1 << 1)
#define MODIFIER_LEFTALT (1 << 2)
#define MODIFIER_RIGHTALT (1 << 3)
#define MODIFIER_LEFTSHIFT (1 << 4)
#define MODIFIER_RIGHTSHIFT (1 << 5)
#define MODIFIER_LEFTMETA (1 << 6)
#define MODIFIER_RIGHTMETA (1 << 7)
#define MODIFIER_CAPS_LOCK (1 << 8)
#define MODIFIER_NUM_LOCK (1 << 9)

// Discards the events queued on the device, so that they are not counted twice,
// then returns the MODIFIER_* flags active on it, or -1 on error
extern "C" int32_t get_modifiers_flags(int fd);

#endif // ESPANSO_DETECT_EVDEV_H