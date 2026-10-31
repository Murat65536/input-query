//! Fallback for platforms without a backend, where no handler can be created.

use crate::input_handler::{Error, KeyCode};

/// No handler exists on this platform.
pub enum InputHandlerBackend {}

impl InputHandlerBackend {
    /// Always fails: the keyboard can't be read on this platform.
    pub fn new() -> Result<Self, Error> {
        Err(Error::Unsupported)
    }

    pub fn snapshot(&self) -> SnapshotBackend {
        match *self {}
    }

    pub fn is_pressed(&self, _key: KeyCode) -> bool {
        match *self {}
    }
}

/// No snapshot exists on this platform.
pub enum SnapshotBackend {}

impl SnapshotBackend {
    pub fn is_pressed(&self, _key: KeyCode) -> bool {
        match *self {}
    }
}
