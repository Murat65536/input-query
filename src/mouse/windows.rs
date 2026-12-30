//! The console a program runs in, on Windows.

use super::{Size, State};
use crate::Error;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::io::AsRawHandle;
use std::thread;
use std::time::Duration;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Console::{
    CONSOLE_MODE, CONSOLE_SCREEN_BUFFER_INFO, CTRL_C_EVENT, ENABLE_EXTENDED_FLAGS,
    ENABLE_MOUSE_INPUT, ENABLE_QUICK_EDIT_MODE, ENABLE_WINDOW_INPUT, FlushConsoleInputBuffer,
    GenerateConsoleCtrlEvent, GetConsoleMode, GetConsoleScreenBufferInfo,
    GetNumberOfConsoleInputEvents, INPUT_RECORD, KEY_EVENT, MOUSE_EVENT, MOUSE_EVENT_RECORD,
    MOUSE_HWHEELED, MOUSE_WHEELED, ReadConsoleInputW, SMALL_RECT, SetConsoleMode,
};

const CTRL_C: u16 = 3;
const WHEEL_CLICK: f32 = 120.0;

pub struct Terminal {
    input: File,
    output: File,
    original: CONSOLE_MODE,
}

impl Terminal {
    pub fn open() -> Result<Self, Error> {
        let open = |name| OpenOptions::new().read(true).write(true).open(name);
        let open = |name| open(name).map_err(|_| Error::NoTerminal);
        let (input, output) = (open("CONIN$")?, open("CONOUT$")?);
        let original = mode(&input).map_err(|_| Error::NoTerminal)?;
        Ok(Self {
            input,
            output,
            original,
        })
    }

    pub fn size(&self) -> Size {
        let window = self.window();
        Size {
            columns: (window.Right - window.Left + 1) as u16,
            rows: (window.Bottom - window.Top + 1) as u16,
            width: 0,
            height: 0,
        }
    }

    // The part of the screen buffer that's shown
    fn window(&self) -> SMALL_RECT {
        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
        // SAFETY: the handle is open and `info` outlives the call
        let _ = unsafe { GetConsoleScreenBufferInfo(handle(&self.output), &mut info) };
        info.srWindow
    }

    pub fn in_pixels(&self) -> bool {
        false
    }

    /// Takes over the console's input.
    pub fn start(&self) -> io::Result<()> {
        set_mode(&self.input, ENABLE_MOUSE_INPUT | ENABLE_EXTENDED_FLAGS)
    }

    pub fn stop(&self) {
        let _ = set_mode(&self.input, self.original);
        // SAFETY: the handle is open
        let _ = unsafe { FlushConsoleInputBuffer(handle(&self.input)) };
    }

    /// Turns on reporting for a program that reads the console itself.
    pub fn turn_on(&self) -> io::Result<()> {
        // crossterm's resize events need window input
        let on = ENABLE_MOUSE_INPUT | ENABLE_WINDOW_INPUT | ENABLE_EXTENDED_FLAGS;
        self.change_mode(on)
    }

    pub fn turn_off(&self) {
        let _ = self.change_mode(self.original);
    }

    // Leaves the modes that aren't for the mouse, as the program may have
    // changed them
    fn change_mode(&self, to: CONSOLE_MODE) -> io::Result<()> {
        let changed = ENABLE_MOUSE_INPUT
            | ENABLE_WINDOW_INPUT
            | ENABLE_EXTENDED_FLAGS
            | ENABLE_QUICK_EDIT_MODE;
        let kept = mode(&self.input)? & !changed;
        set_mode(&self.input, kept | (to & changed))
    }

    pub fn read(&mut self, state: &mut State) {
        let window = self.window();
        let mut interrupted = false;
        let mut records = [INPUT_RECORD::default(); 64];
        // Reading waits if nothing has come
        while self.pending() > 0 {
            let mut count = 0;
            // SAFETY: the handle is open and both references outlive the call
            let read = unsafe { ReadConsoleInputW(handle(&self.input), &mut records, &mut count) };
            if read.is_err() {
                break;
            }
            for record in &records[..count as usize] {
                // SAFETY: `EventType` says which event it is
                match u32::from(record.EventType) {
                    MOUSE_EVENT => read_event(unsafe { &record.Event.MouseEvent }, window, state),
                    KEY_EVENT => {
                        let key = unsafe { &record.Event.KeyEvent };
                        let typed = unsafe { key.uChar.UnicodeChar };
                        interrupted |= key.bKeyDown.as_bool() && typed == CTRL_C;
                    }
                    _ => {}
                }
            }
        }
        if interrupted {
            self.interrupt();
            *state = State::default();
        }
    }

    fn pending(&self) -> u32 {
        let mut count = 0;
        // SAFETY: the handle is open and `count` outlives the call
        let _ = unsafe { GetNumberOfConsoleInputEvents(handle(&self.input), &mut count) };
        count
    }

    fn interrupt(&self) {
        // This usually ends the program, so put the console back first
        self.stop();
        // SAFETY: only signals the programs in this console, as Ctrl+C does
        let _ = unsafe { GenerateConsoleCtrlEvent(CTRL_C_EVENT, 0) };
        // It's handled on another thread
        thread::sleep(Duration::from_millis(100));
        let _ = self.start();
    }
}

fn read_event(event: &MOUSE_EVENT_RECORD, window: SMALL_RECT, state: &mut State) {
    let at = event.dwMousePosition;
    state.at = Some((
        i64::from(at.X) - i64::from(window.Left),
        i64::from(at.Y) - i64::from(window.Top),
    ));
    let buttons = event.dwButtonState;
    // Only for the wheel
    let clicks = f32::from((buttons >> 16) as i16) / WHEEL_CLICK;
    match event.dwEventFlags {
        MOUSE_WHEELED => state.scrolled.y -= clicks,
        MOUSE_HWHEELED => state.scrolled.x += clicks,
        // Left, right, middle and side buttons, to left, middle, right and side
        _ => state.hold(buttons & 0b11001 | (buttons & 0b10) << 1 | (buttons & 0b100) >> 1),
    }
}

fn handle(file: &File) -> HANDLE {
    HANDLE(file.as_raw_handle())
}

fn mode(input: &File) -> io::Result<CONSOLE_MODE> {
    let mut mode = CONSOLE_MODE::default();
    // SAFETY: the handle is open and `mode` outlives the call
    unsafe { GetConsoleMode(handle(input), &mut mode)? };
    Ok(mode)
}

fn set_mode(input: &File, mode: CONSOLE_MODE) -> io::Result<()> {
    // SAFETY: the handle is open
    unsafe { SetConsoleMode(handle(input), mode)? };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{KeyCode, MouseScroll};
    use windows::Win32::System::Console::COORD;

    #[test]
    fn events_are_read() {
        // Scrolled down by 100 lines
        let window = SMALL_RECT {
            Left: 0,
            Top: 100,
            Right: 79,
            Bottom: 123,
        };
        let mut state = State::default();
        let mut event = |buttons: i32, flags| {
            let event = MOUSE_EVENT_RECORD {
                dwMousePosition: COORD { X: 12, Y: 102 },
                dwButtonState: buttons as u32,
                dwControlKeyState: 0,
                dwEventFlags: flags,
            };
            read_event(&event, window, &mut state);
        };
        // Right and back pressed, then a click and a half down, and one right
        event(0b1010, 0);
        event(-180 << 16, MOUSE_WHEELED);
        event(120 << 16, MOUSE_HWHEELED);

        assert_eq!(state.at, Some((12, 2)));
        assert!(state.is_pressed(KeyCode::BtnRight) && state.is_pressed(KeyCode::BtnSide));
        assert!(!state.is_pressed(KeyCode::BtnLeft) && !state.is_pressed(KeyCode::BtnMiddle));
        assert_eq!(state.scrolled, MouseScroll { x: 1.0, y: 1.5 });
    }
}
