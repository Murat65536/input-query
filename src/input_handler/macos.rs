//! macOS implementation using Core Graphics Event APIs.

use crate::input_handler::{Error, KeyCode};
use core_graphics::event_source::CGEventSourceStateID;

/// macOS-specific input handler using CGEventSourceKeyState.
///
/// This implementation queries the keyboard state on-demand using the Core Graphics
/// framework, so it doesn't need a background thread. The state is always current when queried.
///
/// # Permissions
///
/// This requires "Input Monitoring" permission on macOS, which the user grants
/// in System Settings → Privacy & Security → Input Monitoring.
pub struct InputHandlerBackend;

impl InputHandlerBackend {
    /// Creates a new input handler backend, if Input Monitoring is allowed.
    /// Asks the user for it otherwise.
    pub fn new() -> Result<Self, Error> {
        // SAFETY: neither takes arguments
        if unsafe { CGPreflightListenEventAccess() || CGRequestListenEventAccess() } {
            Ok(InputHandlerBackend)
        } else {
            Err(Error::PermissionDenied)
        }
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
        if let Some(button) = Self::to_button(key) {
            // SAFETY: only reads the state of one button
            return unsafe {
                CGEventSourceButtonState(CGEventSourceStateID::CombinedSessionState, button)
            };
        }
        let keycode = Self::to_keycode(key);
        // SAFETY: only reads the state of one key
        unsafe { CGEventSourceKeyState(CGEventSourceStateID::CombinedSessionState, keycode) }
    }

    fn to_button(key: KeyCode) -> Option<u32> {
        match key {
            KeyCode::BtnLeft | KeyCode::BtnMouse => Some(0),
            KeyCode::BtnRight => Some(1),
            KeyCode::BtnMiddle => Some(2),
            KeyCode::BtnSide => Some(3),
            KeyCode::BtnExtra => Some(4),
            _ => None,
        }
    }

    fn to_keycode(key: KeyCode) -> u16 {
        // macOS keycodes based on Carbon/HIToolbox
        match key {
            KeyCode::KeyEsc => 0x35,
            KeyCode::Key1 => 0x12,
            KeyCode::Key2 => 0x13,
            KeyCode::Key3 => 0x14,
            KeyCode::Key4 => 0x15,
            KeyCode::Key5 => 0x17,
            KeyCode::Key6 => 0x16,
            KeyCode::Key7 => 0x1A,
            KeyCode::Key8 => 0x1C,
            KeyCode::Key9 => 0x19,
            KeyCode::Key0 => 0x1D,
            KeyCode::KeyMinus => 0x1B,
            KeyCode::KeyEqual => 0x18,
            KeyCode::KeyBackspace => 0x33,
            KeyCode::KeyTab => 0x30,
            KeyCode::KeyQ => 0x0C,
            KeyCode::KeyW => 0x0D,
            KeyCode::KeyE => 0x0E,
            KeyCode::KeyR => 0x0F,
            KeyCode::KeyT => 0x11,
            KeyCode::KeyY => 0x10,
            KeyCode::KeyU => 0x20,
            KeyCode::KeyI => 0x22,
            KeyCode::KeyO => 0x1F,
            KeyCode::KeyP => 0x23,
            KeyCode::KeyLeftBrace => 0x21,
            KeyCode::KeyRightBrace => 0x1E,
            KeyCode::KeyEnter => 0x24,
            KeyCode::KeyLeftCtrl => 0x3B,
            KeyCode::KeyA => 0x00,
            KeyCode::KeyS => 0x01,
            KeyCode::KeyD => 0x02,
            KeyCode::KeyF => 0x03,
            KeyCode::KeyG => 0x05,
            KeyCode::KeyH => 0x04,
            KeyCode::KeyJ => 0x26,
            KeyCode::KeyK => 0x28,
            KeyCode::KeyL => 0x25,
            KeyCode::KeySemicolon => 0x29,
            KeyCode::KeyApostrophe => 0x27,
            KeyCode::KeyGrave => 0x32,
            KeyCode::KeyLeftShift => 0x38,
            KeyCode::KeyBackslash => 0x2A,
            KeyCode::KeyZ => 0x06,
            KeyCode::KeyX => 0x07,
            KeyCode::KeyC => 0x08,
            KeyCode::KeyV => 0x09,
            KeyCode::KeyB => 0x0B,
            KeyCode::KeyN => 0x2D,
            KeyCode::KeyM => 0x2E,
            KeyCode::KeyComma => 0x2B,
            KeyCode::KeyDot => 0x2F,
            KeyCode::KeySlash => 0x2C,
            KeyCode::KeyRightShift => 0x3C,
            KeyCode::KeyKpAsterisk => 0x43,
            KeyCode::KeyLeftAlt => 0x3A,
            KeyCode::KeySpace => 0x31,
            KeyCode::KeyCapslock => 0x39,
            KeyCode::KeyF1 => 0x7A,
            KeyCode::KeyF2 => 0x78,
            KeyCode::KeyF3 => 0x63,
            KeyCode::KeyF4 => 0x76,
            KeyCode::KeyF5 => 0x60,
            KeyCode::KeyF6 => 0x61,
            KeyCode::KeyF7 => 0x62,
            KeyCode::KeyF8 => 0x64,
            KeyCode::KeyF9 => 0x65,
            KeyCode::KeyF10 => 0x6D,
            KeyCode::KeyNumLock => 0x47,
            KeyCode::KeyF11 => 0x67,
            KeyCode::KeyF12 => 0x6F,
            KeyCode::KeyHome => 0x73,
            KeyCode::KeyUp => 0x7E,
            KeyCode::KeyPageUp => 0x74,
            KeyCode::KeyLeft => 0x7B,
            KeyCode::KeyRight => 0x7C,
            KeyCode::KeyEnd => 0x77,
            KeyCode::KeyDown => 0x7D,
            KeyCode::KeyPageDown => 0x79,
            KeyCode::KeyInsert => 0x72,
            KeyCode::KeyDelete => 0x75,
            KeyCode::KeyMute => 0x4A,
            KeyCode::KeyVolumeDown => 0x49,
            KeyCode::KeyVolumeUp => 0x48,
            KeyCode::KeyLeftmeta => 0x37,
            KeyCode::KeyRightmeta => 0x36,
            KeyCode::KeyRightCtrl => 0x3E,
            KeyCode::KeyRightAlt => 0x3D,
            KeyCode::KeyFn => 0x3F,
            KeyCode::Key102nd => 0x0A,
            KeyCode::KeyYen => 0x5D,
            KeyCode::KeyRo => 0x5E,
            // Eisu and Kana, which Linux gives these names
            KeyCode::KeyHanja => 0x66,
            KeyCode::KeyHangeul | KeyCode::KeyHanguel => 0x68,
            KeyCode::KeyKp0 => 0x52,
            KeyCode::KeyKp1 => 0x53,
            KeyCode::KeyKp2 => 0x54,
            KeyCode::KeyKp3 => 0x55,
            KeyCode::KeyKp4 => 0x56,
            KeyCode::KeyKp5 => 0x57,
            KeyCode::KeyKp6 => 0x58,
            KeyCode::KeyKp7 => 0x59,
            KeyCode::KeyKp8 => 0x5B,
            KeyCode::KeyKp9 => 0x5C,
            KeyCode::KeyKpplus => 0x45,
            KeyCode::KeyKpminus => 0x4E,
            KeyCode::KeyKpdot => 0x41,
            KeyCode::KeyKpslash => 0x4B,
            KeyCode::KeyKpenter => 0x4C,
            KeyCode::KeyKpequal => 0x51,
            KeyCode::KeyKpcomma => 0x5F,
            // Macs take these keys on PC keyboards as F13 to F15
            KeyCode::KeyF13 | KeyCode::KeySysRq => 0x69,
            KeyCode::KeyF14 | KeyCode::KeyScrollLock => 0x6B,
            KeyCode::KeyF15 | KeyCode::KeyPause => 0x71,
            KeyCode::KeyF16 => 0x6A,
            KeyCode::KeyF17 => 0x40,
            KeyCode::KeyF18 => 0x4F,
            KeyCode::KeyF19 => 0x50,
            KeyCode::KeyF20 => 0x5A,
            _ => 0xFFFF,
        }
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

// Core Graphics functions the core-graphics crate doesn't bind
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceKeyState(state: CGEventSourceStateID, key: u16) -> bool;
    fn CGEventSourceButtonState(state: CGEventSourceStateID, button: u32) -> bool;
    // Whether the application has Input Monitoring access (macOS 10.15 and later)
    fn CGPreflightListenEventAccess() -> bool;
    // Asks the user for it if it's missing
    fn CGRequestListenEventAccess() -> bool;
}
