//! The terminal a program runs in, on Unix.

use super::Size;
use super::protocol::{Input, Parser};
use crate::Error;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::mem::MaybeUninit;
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};

// Device attributes, which every terminal answers
const KIND: &str = "\x1b[c";
const PATIENCE: Duration = Duration::from_secs(1);

pub type Settings = libc::termios;

pub struct Terminal {
    tty: File,
}

impl Terminal {
    pub fn open() -> Result<Self, Error> {
        let tty = OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/tty")
            .map_err(|_| Error::NoTerminal)?;
        Ok(Self { tty })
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

    pub fn settings(&self) -> io::Result<Settings> {
        let mut settings = MaybeUninit::uninit();
        // SAFETY: `settings` is only assumed initialized on success
        unsafe {
            if libc::tcgetattr(self.tty.as_raw_fd(), settings.as_mut_ptr()) != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(settings.assume_init())
        }
    }

    /// `flush` drops unread input.
    pub fn restore(&self, settings: &Settings, flush: bool) -> io::Result<()> {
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
    pub fn set_raw(&self, tenths: u8) -> io::Result<()> {
        let mut settings = self.settings()?;
        // SAFETY: `settings` is initialized
        unsafe { libc::cfmakeraw(&mut settings) };
        // Keeps newlines working in the program's output
        settings.c_oflag |= libc::OPOST;
        settings.c_cc[libc::VMIN] = 0;
        settings.c_cc[libc::VTIME] = tenths;
        self.restore(&settings, false)
    }

    pub fn write(&self, text: &str) -> io::Result<()> {
        // Locked so as not to split another escape code
        let mut stdout = io::stdout().lock();
        let _ = stdout.flush();
        (&self.tty).write_all(text.as_bytes())
    }

    pub fn read(&self, bytes: &mut [u8]) -> io::Result<usize> {
        loop {
            match (&self.tty).read(bytes) {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                result => return result,
            }
        }
    }

    /// Returns the control sequences sent in answer. Other input is lost.
    pub fn ask(&self, question: &str) -> io::Result<Vec<String>> {
        let settings = self.settings()?;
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
            let count = self.read(&mut bytes)?;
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

    pub fn interrupt(&self) {
        // SAFETY: only signals this process
        unsafe { libc::raise(libc::SIGINT) };
    }
}
