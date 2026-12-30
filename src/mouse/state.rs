use super::MouseScroll;
use crate::KeyCode;

/// What the mouse is doing, as far as the terminal has said.
#[derive(Debug, Default, PartialEq)]
pub struct State {
    /// In pixels or cells, from 0
    pub at: Option<(i64, i64)>,
    pub scrolled: MouseScroll,
    /// Bits from `button_bit`
    pub held: u32,
    // Since the last update, even if released
    pressed: u32,
}

impl State {
    pub fn is_pressed(&self, button: KeyCode) -> bool {
        button_bit(button).is_some_and(|bit| (self.held | self.pressed) & bit != 0)
    }

    pub fn next_update(&mut self) {
        self.pressed = 0;
    }

    #[cfg(any(unix, windows))]
    pub fn hold(&mut self, buttons: u32) {
        self.held = buttons;
        self.pressed |= buttons;
    }
}

fn button_bit(button: KeyCode) -> Option<u32> {
    let number = match button {
        KeyCode::BtnLeft | KeyCode::BtnMouse => 0,
        KeyCode::BtnMiddle => 1,
        KeyCode::BtnRight => 2,
        KeyCode::BtnSide => 3,
        KeyCode::BtnExtra => 4,
        KeyCode::BtnForward => 5,
        KeyCode::BtnBack => 6,
        _ => return None,
    };
    Some(1 << number)
}
