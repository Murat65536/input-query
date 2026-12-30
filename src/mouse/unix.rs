//! The terminal a program runs in, on Unix.

use super::protocol::{self, Input, Parser};
use super::{Size, State};
use crate::Error;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::mem::MaybeUninit;
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};

// Device attributes, which every terminal answers
const KIND: &str = "\x1b[c";
const PATIENCE: Duration = Duration::from_secs(1);

pub struct Terminal {
    tty: File,
    original: libc::termios,
    pixels: bool,
    parser: Parser,
}

impl Terminal {
    pub fn open() -> Result<Self, Error> {
        let tty = OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/tty")
            .map_err(|_| Error::NoTerminal)?;
        let mut terminal = Self {
            original: settings(&tty).map_err(|_| Error::NoTerminal)?,
            tty,
            pixels: false,
            parser: Parser::default(),
        };
        terminal.pixels = terminal.size().cell().is_some()
            && terminal
                .ask(protocol::ASK_FOR_PIXELS)
                .is_ok_and(|answers| protocol::has_pixels(&answers));
        Ok(terminal)
    }

    pub fn size(&self) -> Size {
        let mut size = libc::winsize {
            ws_row: 0,
            ws_col: 0,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        // SAFETY: the descriptor is open and `size` outlives the call
        unsafe { libc::ioctl(self.tty.as_raw_fd(), libc::TIOCGWINSZ, &mut size) };
        Size {
            columns: size.ws_col,
            rows: size.ws_row,
            width: size.ws_xpixel,
            height: size.ws_ypixel,
        }
    }

    pub fn in_pixels(&self) -> bool {
        self.pixels
    }

    /// Takes over the terminal's input.
    pub fn start(&self) -> io::Result<()> {
        self.set_raw(0)?;
        self.turn_on()
    }

    pub fn stop(&self) {
        // Waits for the terminal to stop, so late reports aren't echoed
        let _ = self.ask(protocol::turn_off(self.pixels));
        let _ = self.restore(&self.original, true);
    }

    /// Turns on reporting for a program that reads the terminal itself.
    pub fn turn_on(&self) -> io::Result<()> {
        self.write(protocol::turn_on(self.pixels))
    }

    pub fn turn_off(&self) {
        let _ = self.write(protocol::turn_off(self.pixels));
    }

    pub fn read(&mut self, state: &mut State) {
        let mut interrupted = false;
        let mut bytes = [0; 1024];
        loop {
            let count = self.read_bytes(&mut bytes).unwrap_or(0);
            for &byte in &bytes[..count] {
                match self.parser.next(byte) {
                    Some(Input::Sequence(sequence)) => protocol::read_sequence(&sequence, state),
                    Some(Input::Interrupt) => interrupted = true,
                    None => {}
                }
            }
            if count < bytes.len() {
                break;
            }
        }
        if interrupted {
            self.interrupt();
            *state = State::default();
        }
    }

    fn interrupt(&self) {
        // This usually ends the program, so put the terminal back first
        self.stop();
        // SAFETY: only signals this process
        unsafe { libc::raise(libc::SIGINT) };
        let _ = self.start();
    }

    /// `flush` drops unread input.
    fn restore(&self, settings: &libc::termios, flush: bool) -> io::Result<()> {
        let when = if flush {
            libc::TCSAFLUSH
        } else {
            libc::TCSANOW
        };
        // SAFETY: the descriptor is open and `settings` is initialized
        if unsafe { libc::tcsetattr(self.tty.as_raw_fd(), when, settings) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Reads give up after `tenths` of a second without input.
    fn set_raw(&self, tenths: u8) -> io::Result<()> {
        let mut settings = settings(&self.tty)?;
        // SAFETY: `settings` is initialized
        unsafe { libc::cfmakeraw(&mut settings) };
        // Keeps newlines working in the program's output
        settings.c_oflag |= libc::OPOST;
        settings.c_cc[libc::VMIN] = 0;
        settings.c_cc[libc::VTIME] = tenths;
        self.restore(&settings, false)
    }

    fn write(&self, text: &str) -> io::Result<()> {
        // Locked so as not to split another escape code
        let mut stdout = io::stdout().lock();
        let _ = stdout.flush();
        (&self.tty).write_all(text.as_bytes())
    }

    fn read_bytes(&self, bytes: &mut [u8]) -> io::Result<usize> {
        loop {
            match (&self.tty).read(bytes) {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                result => return result,
            }
        }
    }

    /// Returns the control sequences sent in answer. Other input is lost.
    fn ask(&self, question: &str) -> io::Result<Vec<String>> {
        let settings = settings(&self.tty)?;
        self.set_raw(1)?;
        let answers = self.ask_raw(question);
        self.restore(&settings, false)?;
        answers
    }

    fn ask_raw(&self, question: &str) -> io::Result<Vec<String>> {
        // Answers come in order, so the one to `KIND` is the last
        self.write(&format!("{question}{KIND}"))?;
        let deadline = Instant::now() + PATIENCE;
        let mut parser = Parser::default();
        let mut answers = Vec::new();
        while Instant::now() < deadline {
            let mut bytes = [0; 256];
            let count = self.read_bytes(&mut bytes)?;
            for &byte in &bytes[..count] {
                if let Some(Input::Sequence(answer)) = parser.next(byte) {
                    if answer.starts_with('?') && answer.ends_with('c') {
                        return Ok(answers);
                    }
                    answers.push(answer);
                }
            }
        }
        Ok(answers)
    }
}

fn settings(tty: &File) -> io::Result<libc::termios> {
    let mut settings = MaybeUninit::uninit();
    // SAFETY: `settings` is only assumed initialized on success
    unsafe {
        if libc::tcgetattr(tty.as_raw_fd(), settings.as_mut_ptr()) != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(settings.assume_init())
    }
}
