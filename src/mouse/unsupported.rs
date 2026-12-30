//! Fallback for platforms where the terminal can't be read.

use super::Size;
use crate::Error;
use std::io;

pub enum Settings {}

pub enum Terminal {}

impl Terminal {
    pub fn open() -> Result<Self, Error> {
        Err(Error::Unsupported)
    }

    pub fn size(&self) -> Size {
        match *self {}
    }

    pub fn settings(&self) -> io::Result<Settings> {
        match *self {}
    }

    pub fn restore(&self, _settings: &Settings, _flush: bool) -> io::Result<()> {
        match *self {}
    }

    pub fn set_raw(&self, _tenths: u8) -> io::Result<()> {
        match *self {}
    }

    pub fn write(&self, _text: &str) -> io::Result<()> {
        match *self {}
    }

    pub fn read(&self, _bytes: &mut [u8]) -> io::Result<usize> {
        match *self {}
    }

    pub fn ask(&self, _question: &str) -> io::Result<Vec<String>> {
        match *self {}
    }

    pub fn interrupt(&self) {
        match *self {}
    }
}
