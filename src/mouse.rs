//! The mouse, as the terminal reports it.

mod protocol;
#[cfg(test)]
mod tests;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix::{Settings, Terminal};

#[cfg(not(unix))]
mod unsupported;
#[cfg(not(unix))]
use unsupported::{Settings, Terminal};

use crate::{Error, KeyCode};
use protocol::{Input, Parser, State};

/// Where the mouse is, in cells from the top left corner of the terminal.
///
/// Fractional if the terminal reports pixels, otherwise the middle of a cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MousePosition {
    pub column: f32,
    pub row: f32,
}

/// How far the mouse has scrolled, in wheel clicks.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MouseScroll {
    /// Positive is right
    pub x: f32,
    /// Positive is down
    pub y: f32,
}

/// Reads the mouse from the terminal the program runs in.
///
/// This takes over the terminal's input until dropped, except for Ctrl+C.
/// Programs that read the terminal themselves need [`MouseCapture`] instead.
///
/// ```no_run
/// use input_query::{KeyCode, MouseHandler};
/// use std::thread;
/// use std::time::Duration;
///
/// let mut mouse = MouseHandler::new().expect("can't read the mouse");
///
/// while !mouse.is_pressed(KeyCode::BtnRight) {
///     mouse.update();
///     if let Some(position) = mouse.position() {
///         println!("{}, {}", position.column, position.row);
///     }
///     thread::sleep(Duration::from_millis(10));
/// }
/// ```
pub struct MouseHandler {
    terminal: Terminal,
    original: Settings,
    pixels: bool,
    parser: Parser,
    state: State,
}

impl MouseHandler {
    /// Turns on mouse reporting.
    ///
    /// # Errors
    ///
    /// Fails if the program isn't running in a terminal, or isn't on Unix.
    pub fn new() -> Result<Self, Error> {
        let terminal = Terminal::open()?;
        let original = terminal.settings().map_err(|_| Error::NoTerminal)?;
        let handler = Self {
            pixels: has_pixels(&terminal),
            terminal,
            original,
            parser: Parser::default(),
            state: State::default(),
        };
        handler.start().map_err(|_| Error::NoTerminal)?;
        Ok(handler)
    }

    fn start(&self) -> std::io::Result<()> {
        self.terminal.set_raw(0)?;
        self.terminal.write(protocol::turn_on(self.pixels))
    }

    fn stop(&self) {
        // Waits for the terminal to stop, so late reports aren't echoed
        let _ = self.terminal.ask(protocol::turn_off(self.pixels));
        let _ = self.terminal.restore(&self.original, true);
    }

    /// Reads what the mouse has done since the last update. Call it once a frame.
    pub fn update(&mut self) {
        self.state.next_update();
        let mut interrupted = false;
        let mut bytes = [0; 1024];
        loop {
            let count = self.terminal.read(&mut bytes).unwrap_or(0);
            for &byte in &bytes[..count] {
                match self.parser.next(byte) {
                    Some(Input::Sequence(sequence)) => self.state.read(&sequence),
                    Some(Input::Interrupt) => interrupted = true,
                    None => {}
                }
            }
            if count < bytes.len() {
                break;
            }
        }
        if interrupted {
            // This usually ends the program, so put the terminal back first
            self.stop();
            self.terminal.interrupt();
            self.state = State::default();
            let _ = self.start();
        }
    }

    /// Where the mouse is, if known. Not all terminals say when it leaves.
    pub fn position(&self) -> Option<MousePosition> {
        let at = self.state.at?;
        Some(self.terminal.size().position(at, self.pixels))
    }

    /// Checks if a mouse button, like [`KeyCode::BtnLeft`], is currently pressed.
    ///
    /// A click shorter than an update still counts for one.
    pub fn is_pressed(&self, button: KeyCode) -> bool {
        self.state.is_pressed(button)
    }

    /// How far the mouse has scrolled since this was last called.
    pub fn take_scroll(&mut self) -> MouseScroll {
        std::mem::take(&mut self.state.scrolled)
    }

    /// Whether the terminal reports pixels rather than cells.
    pub fn in_pixels(&self) -> bool {
        self.pixels
    }
}

impl Drop for MouseHandler {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Turns on mouse reporting for programs that read the terminal themselves.
///
/// Use it in place of crossterm's `EnableMouseCapture`. Events may then be in
/// pixels, so convert them with [`position`](Self::position):
///
/// ```ignore
/// let mouse = MouseCapture::new()?;
/// if let Event::Mouse(event) = crossterm::event::read()? {
///     let position = mouse.position(event.column, event.row);
/// }
/// ```
///
/// In debug builds, crossterm 0.29 panics on pixel 0, at the left and top edges.
pub struct MouseCapture {
    terminal: Terminal,
    pixels: bool,
}

impl MouseCapture {
    /// Turns on mouse reporting. Call this before anything reads the terminal.
    ///
    /// # Errors
    ///
    /// Fails if the program isn't running in a terminal, or isn't on Unix.
    pub fn new() -> Result<Self, Error> {
        let terminal = Terminal::open()?;
        let pixels = has_pixels(&terminal);
        terminal
            .write(protocol::turn_on(pixels))
            .map_err(|_| Error::NoTerminal)?;
        Ok(Self { terminal, pixels })
    }

    /// Converts the column and row of a crossterm mouse event.
    pub fn position(&self, column: u16, row: u16) -> MousePosition {
        // crossterm 0.29 wraps pixel 0 to this in release builds
        let count = |at| if at == u16::MAX { 0 } else { i64::from(at) };
        let at = (count(column), count(row));
        self.terminal.size().position(at, self.pixels)
    }

    /// Whether the terminal reports pixels rather than cells.
    pub fn in_pixels(&self) -> bool {
        self.pixels
    }
}

impl Drop for MouseCapture {
    fn drop(&mut self) {
        let _ = self.terminal.write(protocol::turn_off(self.pixels));
    }
}

fn has_pixels(terminal: &Terminal) -> bool {
    terminal.size().cell().is_some()
        && terminal
            .ask(protocol::ASK_FOR_PIXELS)
            .is_ok_and(|answers| protocol::has_pixels(&answers))
}

// Zeros are unknown
#[derive(Debug, Clone, Copy)]
struct Size {
    columns: u16,
    rows: u16,
    width: u16,
    height: u16,
}

impl Size {
    // In pixels
    fn cell(self) -> Option<(i64, i64)> {
        let across = self.width.checked_div(self.columns)?;
        let down = self.height.checked_div(self.rows)?;
        (across > 0 && down > 0).then_some((across.into(), down.into()))
    }

    fn position(self, at: (i64, i64), pixels: bool) -> MousePosition {
        let cell = self.cell().filter(|_| pixels).unwrap_or((1, 1));
        let in_cells = |at: i64, cell: i64, count: u16| {
            let last = match count {
                0 => i64::MAX,
                count => i64::from(count) * cell - 1,
            };
            (at.clamp(0, last) as f32 + 0.5) / cell as f32
        };
        MousePosition {
            column: in_cells(at.0, cell.0, self.columns),
            row: in_cells(at.1, cell.1, self.rows),
        }
    }
}
