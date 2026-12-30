//! Fallback for platforms where the terminal can't be read.

use super::{Size, State};
use crate::Error;
use std::io;

pub enum Terminal {}

impl Terminal {
    pub fn open() -> Result<Self, Error> {
        Err(Error::Unsupported)
    }

    pub fn size(&self) -> Size {
        match *self {}
    }

    pub fn in_pixels(&self) -> bool {
        match *self {}
    }

    pub fn start(&self) -> io::Result<()> {
        match *self {}
    }

    pub fn stop(&self) {
        match *self {}
    }

    pub fn turn_on(&self) -> io::Result<()> {
        match *self {}
    }

    pub fn turn_off(&self) {
        match *self {}
    }

    pub fn read(&mut self, _state: &mut State) {
        match *self {}
    }
}
