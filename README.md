# Input Query

A cross-platform Rust library for querying keyboard key states without requiring a window context, and the mouse in a terminal.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
## Usage

```rust
use input_query::{InputHandler, KeyCode};
use std::thread;
use std::time::Duration;

fn main() {
    let handler = InputHandler::new().expect("can't read the keyboard");

    loop {
        if handler.is_pressed(KeyCode::KeyEsc) {
            println!("Escape key is pressed!");
            break;
        }
        
        if handler.is_pressed(KeyCode::KeySpace) {
            println!("Space bar is pressed!");
        }
        
        // Your application logic here
        thread::sleep(Duration::from_millis(10));
    }
}
```

### Mouse

In a terminal, `MouseHandler` reads the mouse:

```rust
use input_query::{KeyCode, MouseHandler};
use std::thread;
use std::time::Duration;

fn main() {
    let mut mouse = MouseHandler::new().expect("can't read the mouse");

    while !mouse.is_pressed(KeyCode::BtnRight) {
        mouse.update();

        // In cells, and parts of one if the terminal reports pixels
        if let Some(position) = mouse.position() {
            println!("{}, {}", position.column, position.row);
        }

        thread::sleep(Duration::from_millis(10));
    }
}
```

Positions are precise to the pixel in terminals with SGR-Pixels (mode 1016), such as kitty and Ghostty, and to the cell in others and on Windows.

`MouseHandler` takes over the terminal's input. If your program already reads it, such as with crossterm, use `MouseCapture` instead.

## Platform-Specific Setup

### Linux

On Linux, you need read access to input devices.

Add your user to the `input` group:
   ```bash
   sudo usermod -aG input $USER
   ```
   Then log out and log back in.

### macOS

On macOS, the application needs "Input Monitoring" permission:

1. Run your application, which asks for the permission
2. Allow it in **System Settings → Privacy & Security → Input Monitoring**
3. Restart your application

A program run in a terminal uses the terminal's permission.

### Windows

No special setup required on Windows.