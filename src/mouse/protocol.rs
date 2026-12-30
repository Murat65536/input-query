//! Escape codes for reporting the mouse.

use super::State;

pub const ASK_FOR_PIXELS: &str = "\x1b[?1016$p";

pub fn has_pixels(answers: &[String]) -> bool {
    // On, off or always on
    answers
        .iter()
        .any(|answer| matches!(answer.as_str(), "?1016;1$y" | "?1016;2$y" | "?1016;3$y"))
}

// Sets the encoding first, so no reports come in the default one
pub fn turn_on(pixels: bool) -> &'static str {
    if pixels {
        "\x1b[?1006h\x1b[?1016h\x1b[?1000h\x1b[?1002h\x1b[?1003h"
    } else {
        "\x1b[?1006h\x1b[?1000h\x1b[?1002h\x1b[?1003h"
    }
}

pub fn turn_off(pixels: bool) -> &'static str {
    if pixels {
        "\x1b[?1003l\x1b[?1002l\x1b[?1000l\x1b[?1016l\x1b[?1006l"
    } else {
        "\x1b[?1003l\x1b[?1002l\x1b[?1000l\x1b[?1006l"
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Input {
    /// Without the leading `ESC [`
    Sequence(String),
    /// Ctrl+C
    Interrupt,
}

/// Finds control sequences, even split between reads, and skips all else.
#[derive(Default)]
pub struct Parser {
    pending: Vec<u8>,
}

impl Parser {
    // Longer ones are skipped
    const LONGEST: usize = 256;

    pub fn next(&mut self, byte: u8) -> Option<Input> {
        match (self.pending.len(), byte) {
            (_, 0x03) => {
                self.pending.clear();
                return Some(Input::Interrupt);
            }
            (_, 0x1b) => {
                self.pending.clear();
                self.pending.push(byte);
            }
            (1, b'[') => self.pending.push(byte),
            (2..Self::LONGEST, b' '..=b'?') => self.pending.push(byte),
            (2..=Self::LONGEST, b'@'..=b'~') => {
                self.pending.push(byte);
                let sequence = String::from_utf8_lossy(&self.pending[2..]).into_owned();
                self.pending.clear();
                return Some(Input::Sequence(sequence));
            }
            _ => self.pending.clear(),
        }
        None
    }
}

// Bits in the first number of an SGR report
const MOTION: u32 = 1 << 5;
// Only from kitty
const LEFT_WINDOW: u32 = 1 << 8;

/// Takes in a sequence, if it's a report of the mouse.
pub fn read_sequence(sequence: &str, state: &mut State) {
    if let Some(report) = sequence.strip_prefix('<') {
        // Malformed reports are ignored
        let _ = read_report(report, state);
    }
}

// button;x;y, then M for a press or m for a release
fn read_report(report: &str, state: &mut State) -> Option<()> {
    let (report, released) = match report.strip_suffix('m') {
        Some(report) => (report, true),
        None => (report.strip_suffix('M')?, false),
    };
    let mut numbers = report.split(';');
    let code: u32 = numbers.next()?.parse().ok()?;
    let x: i64 = numbers.next()?.parse().ok()?;
    let y: i64 = numbers.next()?.parse().ok()?;

    if code & LEFT_WINDOW != 0 {
        state.at = None;
        return Some(());
    }
    state.at = Some((x.saturating_sub(1), y.saturating_sub(1)));

    // 0-2 are the main buttons, 3 is none, 4-7 scroll, 8-11 are side buttons
    let button = code & 0b11 | (code & 0b1100_0000) >> 4;
    let bit = match button {
        0..=2 => 1 << button,
        8..=11 => 1 << (button - 5),
        _ => 0,
    };
    if code & MOTION != 0 {
        // 3 makes up for a missed release
        state.hold(if button == 3 { 0 } else { state.held | bit });
    } else if released {
        state.hold(state.held & !bit);
    } else {
        state.hold(state.held | bit);
        match button {
            4 => state.scrolled.y -= 1.0,
            5 => state.scrolled.y += 1.0,
            6 => state.scrolled.x -= 1.0,
            7 => state.scrolled.x += 1.0,
            _ => {}
        }
    }
    Some(())
}
