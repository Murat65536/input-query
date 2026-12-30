//! Windows implementation using Win32 GetAsyncKeyState API.

use crate::input_handler::{Error, KeyCode};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VIRTUAL_KEY};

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
        let vk = Self::to_virtual_key(key);
        unsafe {
            GetAsyncKeyState(vk.0 as i32) as u16 & 0x8000 != 0
        }
    }

    fn to_virtual_key(key: KeyCode) -> VIRTUAL_KEY {
        VIRTUAL_KEY(match key {
            KeyCode::KeyEsc => 0x1B,
            KeyCode::Key1 => 0x31,
            KeyCode::Key2 => 0x32,
            KeyCode::Key3 => 0x33,
            KeyCode::Key4 => 0x34,
            KeyCode::Key5 => 0x35,
            KeyCode::Key6 => 0x36,
            KeyCode::Key7 => 0x37,
            KeyCode::Key8 => 0x38,
            KeyCode::Key9 => 0x39,
            KeyCode::Key0 => 0x30,
            KeyCode::KeyMinus => 0xBD,
            KeyCode::KeyEqual => 0xBB,
            KeyCode::KeyBackspace => 0x08,
            KeyCode::KeyTab => 0x09,
            KeyCode::KeyQ => 0x51,
            KeyCode::KeyW => 0x57,
            KeyCode::KeyE => 0x45,
            KeyCode::KeyR => 0x52,
            KeyCode::KeyT => 0x54,
            KeyCode::KeyY => 0x59,
            KeyCode::KeyU => 0x55,
            KeyCode::KeyI => 0x49,
            KeyCode::KeyO => 0x4F,
            KeyCode::KeyP => 0x50,
            KeyCode::KeyLeftBrace => 0xDB,
            KeyCode::KeyRightBrace => 0xDD,
            KeyCode::KeyEnter => 0x0D,
            KeyCode::KeyLeftCtrl => 0xA2,
            KeyCode::KeyA => 0x41,
            KeyCode::KeyS => 0x53,
            KeyCode::KeyD => 0x44,
            KeyCode::KeyF => 0x46,
            KeyCode::KeyG => 0x47,
            KeyCode::KeyH => 0x48,
            KeyCode::KeyJ => 0x4A,
            KeyCode::KeyK => 0x4B,
            KeyCode::KeyL => 0x4C,
            KeyCode::KeySemicolon => 0xBA,
            KeyCode::KeyApostrophe => 0xDE,
            KeyCode::KeyGrave => 0xC0,
            KeyCode::KeyLeftShift => 0xA0,
            KeyCode::KeyBackslash => 0xDC,
            KeyCode::KeyZ => 0x5A,
            KeyCode::KeyX => 0x58,
            KeyCode::KeyC => 0x43,
            KeyCode::KeyV => 0x56,
            KeyCode::KeyB => 0x42,
            KeyCode::KeyN => 0x4E,
            KeyCode::KeyM => 0x4D,
            KeyCode::KeyComma => 0xBC,
            KeyCode::KeyDot => 0xBE,
            KeyCode::KeySlash => 0xBF,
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
            KeyCode::Key102nd => 0xE2,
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
            KeyCode::KeyRo => 0xC1,
            KeyCode::KeyKpcomma => 0xC2,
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
