//! # input_query
//!
//! A cross-platform Rust library for querying keyboard key states without requiring a window context,
//! and the mouse in a terminal.
//!
//! ## Usage
//!
//! ```no_run
//! use input_query::{InputHandler, KeyCode};
//! use std::thread;
//! use std::time::Duration;
//!
//! let handler = InputHandler::new().expect("can't read the keyboard");
//!
//! loop {
//!     if handler.is_pressed(KeyCode::KeyEsc) {
//!         println!("Escape key is pressed!");
//!         break;
//!     }
//!     
//!     if handler.is_pressed(KeyCode::KeySpace) {
//!         println!("Space bar is pressed!");
//!     }
//!     
//!     thread::sleep(Duration::from_millis(10));
//! }
//! ```
//!
//! To check several keys at once, [`InputHandler::snapshot`] reads them all
//! together, which is cheaper than many [`is_pressed`](InputHandler::is_pressed)
//! calls on Linux.
//!
//! Keys are read whichever window has focus. An application that knows when it
//! has focus can pass that on with [`InputHandler::set_focused`], so keys only
//! count while it does.
//!
//! ## Mouse
//!
//! In a terminal on Unix, [`MouseHandler`] reads the mouse, in pixels if the
//! terminal supports it. Programs that already read the terminal, such as with
//! crossterm, can use [`MouseCapture`].
//!
//! ## Note on Permissions
//!
//! - **Linux**: Requires read access to `/dev/input/event*` devices. You may need to add your user
//!   to the `input` group or run with appropriate permissions. Without it,
//!   [`InputHandler::new`] returns [`Error::PermissionDenied`].
//! - **macOS**: Requires accessibility permissions. The application may need to be granted
//!   "Input Monitoring" permission in System Preferences → Security & Privacy → Privacy.
//! - **Windows**: No special permissions required.
//!
//! On other platforms, [`InputHandler::new`] returns [`Error::Unsupported`].
//!
//! Reading the mouse needs no permission. It isn't supported on Windows yet.

pub mod input_handler;
pub use input_handler::{Error, InputHandler, KeyCode, Snapshot};

mod mouse;
pub use mouse::{MouseCapture, MouseHandler, MousePosition, MouseScroll};
