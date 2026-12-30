//! Windows implementation using Win32 GetAsyncKeyState API.

use crate::input_handler::{Error, KeyCode};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyboardLayout, HKL, MAPVK_VSC_TO_VK, MapVirtualKeyExW, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

/// Windows-specific input handler backend
pub struct InputHandlerBackend;

impl InputHandlerBackend {
    /// Creates a new input handler backend. Windows needs no permission.
    pub fn new() -> Result<Self, Error> {
        Ok(InputHandlerBackend)
    }

    /// Keys are read cheaply one at a time, so a snapshot reads them when queried.
    pub fn snapshot(&self) -> SnapshotBackend {
        SnapshotBackend
    }

    /// Checks if a specific key is currently pressed.
    ///
    /// # Arguments
    ///
    /// * `key` - The key code to check
    ///
    /// # Returns
    ///
    /// `true` if the key is currently pressed, `false` otherwise.
    pub fn is_pressed(&self, key: KeyCode) -> bool {
        let vk = match Self::to_scan_code(key) {
            Some(scan_code) => Self::at_position(scan_code, Self::layout()),
            None => Self::to_virtual_key(key),
        };
        unsafe {
            GetAsyncKeyState(vk.0 as i32) as u16 & 0x8000 != 0
        }
    }

    /// The layout of the window in use, which Windows reads keys with.
    fn layout() -> HKL {
        // SAFETY: none of these take pointers
        unsafe {
            let layout = GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(), None));
            if layout.is_invalid() {
                GetKeyboardLayout(0)
            } else {
                layout
            }
        }
    }

    fn at_position(scan_code: u32, layout: HKL) -> VIRTUAL_KEY {
        // SAFETY: takes no pointers
        VIRTUAL_KEY(unsafe { MapVirtualKeyExW(scan_code, MAPVK_VSC_TO_VK, Some(layout)) } as u16)
    }

    /// The position of a key that depends on the layout.
    fn to_scan_code(key: KeyCode) -> Option<u32> {
        Some(match key {
            KeyCode::Key1 => 0x02,
            KeyCode::Key2 => 0x03,
            KeyCode::Key3 => 0x04,
            KeyCode::Key4 => 0x05,
            KeyCode::Key5 => 0x06,
            KeyCode::Key6 => 0x07,
            KeyCode::Key7 => 0x08,
            KeyCode::Key8 => 0x09,
            KeyCode::Key9 => 0x0A,
            KeyCode::Key0 => 0x0B,
            KeyCode::KeyMinus => 0x0C,
            KeyCode::KeyEqual => 0x0D,
            KeyCode::KeyQ => 0x10,
            KeyCode::KeyW => 0x11,
            KeyCode::KeyE => 0x12,
            KeyCode::KeyR => 0x13,
            KeyCode::KeyT => 0x14,
            KeyCode::KeyY => 0x15,
            KeyCode::KeyU => 0x16,
            KeyCode::KeyI => 0x17,
            KeyCode::KeyO => 0x18,
            KeyCode::KeyP => 0x19,
            KeyCode::KeyLeftBrace => 0x1A,
            KeyCode::KeyRightBrace => 0x1B,
            KeyCode::KeyA => 0x1E,
            KeyCode::KeyS => 0x1F,
            KeyCode::KeyD => 0x20,
            KeyCode::KeyF => 0x21,
            KeyCode::KeyG => 0x22,
            KeyCode::KeyH => 0x23,
            KeyCode::KeyJ => 0x24,
            KeyCode::KeyK => 0x25,
            KeyCode::KeyL => 0x26,
            KeyCode::KeySemicolon => 0x27,
            KeyCode::KeyApostrophe => 0x28,
            KeyCode::KeyGrave => 0x29,
            KeyCode::KeyBackslash => 0x2B,
            KeyCode::KeyZ => 0x2C,
            KeyCode::KeyX => 0x2D,
            KeyCode::KeyC => 0x2E,
            KeyCode::KeyV => 0x2F,
            KeyCode::KeyB => 0x30,
            KeyCode::KeyN => 0x31,
            KeyCode::KeyM => 0x32,
            KeyCode::KeyComma => 0x33,
            KeyCode::KeyDot => 0x34,
            KeyCode::KeySlash => 0x35,
            KeyCode::Key102nd => 0x56,
            KeyCode::KeyRo => 0x73,
            KeyCode::KeyYen => 0x7D,
            KeyCode::KeyKpcomma => 0x7E,
            _ => return None,
        })
    }

    fn to_virtual_key(key: KeyCode) -> VIRTUAL_KEY {
        VIRTUAL_KEY(match key {
            KeyCode::KeyEsc => 0x1B,
            KeyCode::KeyBackspace => 0x08,
            KeyCode::KeyTab => 0x09,
            KeyCode::KeyEnter => 0x0D,
            KeyCode::KeyLeftCtrl => 0xA2,
            KeyCode::KeyLeftShift => 0xA0,
            KeyCode::KeyRightShift => 0xA1,
            KeyCode::KeyKpAsterisk => 0x6A,
            KeyCode::KeyLeftAlt => 0xA4,
            KeyCode::KeySpace => 0x20,
            KeyCode::KeyCapslock => 0x14,
            KeyCode::KeyF1 => 0x70,
            KeyCode::KeyF2 => 0x71,
            KeyCode::KeyF3 => 0x72,
            KeyCode::KeyF4 => 0x73,
            KeyCode::KeyF5 => 0x74,
            KeyCode::KeyF6 => 0x75,
            KeyCode::KeyF7 => 0x76,
            KeyCode::KeyF8 => 0x77,
            KeyCode::KeyF9 => 0x78,
            KeyCode::KeyF10 => 0x79,
            KeyCode::KeyNumLock => 0x90,
            KeyCode::KeyScrollLock => 0x91,
            KeyCode::KeyF11 => 0x7A,
            KeyCode::KeyF12 => 0x7B,
            KeyCode::KeySysRq => 0x2C,
            KeyCode::KeyHome => 0x24,
            KeyCode::KeyUp => 0x26,
            KeyCode::KeyPageUp => 0x21,
            KeyCode::KeyLeft => 0x25,
            KeyCode::KeyRight => 0x27,
            KeyCode::KeyEnd => 0x23,
            KeyCode::KeyDown => 0x28,
            KeyCode::KeyPageDown => 0x22,
            KeyCode::KeyInsert => 0x2D,
            KeyCode::KeyDelete => 0x2E,
            KeyCode::KeyMute => 0xAD,
            KeyCode::KeyVolumeDown => 0xAE,
            KeyCode::KeyVolumeUp => 0xAF,
            KeyCode::KeyPause => 0x13,
            KeyCode::KeyLeftmeta => 0x5B,
            KeyCode::KeyRightmeta => 0x5C,
            KeyCode::KeyNextsong => 0xB0,
            KeyCode::KeyPlayPause => 0xB3,
            KeyCode::KeyPrevioussong => 0xB1,
            KeyCode::KeyStopcd => 0xB2,
            KeyCode::KeyPrint => 0x2C,
            KeyCode::KeyRightCtrl => 0xA3,
            KeyCode::KeyRightAlt => 0xA5,
            KeyCode::KeyCompose => 0x5D,
            KeyCode::KeyKp0 => 0x60,
            KeyCode::KeyKp1 => 0x61,
            KeyCode::KeyKp2 => 0x62,
            KeyCode::KeyKp3 => 0x63,
            KeyCode::KeyKp4 => 0x64,
            KeyCode::KeyKp5 => 0x65,
            KeyCode::KeyKp6 => 0x66,
            KeyCode::KeyKp7 => 0x67,
            KeyCode::KeyKp8 => 0x68,
            KeyCode::KeyKp9 => 0x69,
            KeyCode::KeyKpplus => 0x6B,
            KeyCode::KeyKpminus => 0x6D,
            KeyCode::KeyKpdot => 0x6E,
            KeyCode::KeyKpslash => 0x6F,
            // KeyKpenter can't be told apart from KeyEnter
            KeyCode::KeyF13 => 0x7C,
            KeyCode::KeyF14 => 0x7D,
            KeyCode::KeyF15 => 0x7E,
            KeyCode::KeyF16 => 0x7F,
            KeyCode::KeyF17 => 0x80,
            KeyCode::KeyF18 => 0x81,
            KeyCode::KeyF19 => 0x82,
            KeyCode::KeyF20 => 0x83,
            KeyCode::KeyF21 => 0x84,
            KeyCode::KeyF22 => 0x85,
            KeyCode::KeyF23 => 0x86,
            KeyCode::KeyF24 => 0x87,
            KeyCode::KeyHangeul | KeyCode::KeyHanguel => 0x15,
            KeyCode::KeyHanja => 0x19,
            KeyCode::KeyHenkan => 0x1C,
            KeyCode::KeyMuhenkan => 0x1D,
            KeyCode::KeyBreak => 0x03,
            KeyCode::KeyClear => 0x0C,
            KeyCode::KeyHelp => 0x2F,
            KeyCode::KeySleep => 0x5F,
            KeyCode::KeyBack => 0xA6,
            KeyCode::KeyForward => 0xA7,
            KeyCode::KeyRefresh => 0xA8,
            KeyCode::KeyStop => 0xA9,
            KeyCode::KeySearch => 0xAA,
            KeyCode::KeyBookmarks => 0xAB,
            KeyCode::KeyHomepage => 0xAC,
            KeyCode::KeyMail => 0xB4,
            KeyCode::KeyMedia => 0xB5,
            KeyCode::KeyComputer => 0xB6,
            KeyCode::KeyCalc => 0xB7,
            KeyCode::BtnLeft | KeyCode::BtnMouse => 0x01,
            KeyCode::BtnRight => 0x02,
            KeyCode::BtnMiddle => 0x04,
            KeyCode::BtnSide => 0x05,
            KeyCode::BtnExtra => 0x06,
            _ => 0,
        })
    }
}

/// Reads keys when queried, since reading one is cheap
pub struct SnapshotBackend;

impl SnapshotBackend {
    /// Checks if a specific key is currently pressed.
    pub fn is_pressed(&self, key: KeyCode) -> bool {
        InputHandlerBackend.is_pressed(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyboardLayoutList, KLF_NOTELLSHELL, LoadKeyboardLayoutW, UnloadKeyboardLayout, VK_A,
        VK_Q, VK_W, VK_Z,
    };
    use windows::core::{PCWSTR, w};

    fn keys_at_w_and_a(layout: PCWSTR) -> [VIRTUAL_KEY; 2] {
        // SAFETY: `layout` is a string literal, and what it loads is unloaded
        // only if it wasn't already there
        unsafe {
            let count = GetKeyboardLayoutList(None);
            let layout = LoadKeyboardLayoutW(layout, KLF_NOTELLSHELL).unwrap();
            let keys = [KeyCode::KeyW, KeyCode::KeyA].map(|key| {
                InputHandlerBackend::at_position(
                    InputHandlerBackend::to_scan_code(key).unwrap(),
                    layout,
                )
            });
            if GetKeyboardLayoutList(None) > count {
                let _ = UnloadKeyboardLayout(layout);
            }
            keys
        }
    }

    #[test]
    fn keys_are_found_by_position() {
        assert_eq!(keys_at_w_and_a(w!("00000409")), [VK_W, VK_A]);
        // French
        assert_eq!(keys_at_w_and_a(w!("0000040C")), [VK_Z, VK_Q]);
    }
}
