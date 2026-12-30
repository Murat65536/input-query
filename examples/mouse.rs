use input_query::{KeyCode, MouseHandler};
use std::thread;
use std::time::Duration;

fn main() {
    let mut mouse = match MouseHandler::new() {
        Ok(mouse) => mouse,
        Err(error) => {
            eprintln!("Can't read the mouse: {error}");
            return;
        }
    };

    println!("Press ctrl+c to quit");
    let precision = if mouse.in_pixels() { "pixel" } else { "cell" };
    println!("This terminal reports the mouse by {precision}");

    let mut last_position = None;
    loop {
        mouse.update();

        let position = mouse.position();
        if position != last_position {
            match position {
                Some(position) => println!("At {:.2}, {:.2}", position.column, position.row),
                None => println!("Left the terminal"),
            }
            last_position = position;
        }

        if mouse.is_pressed(KeyCode::BtnLeft) {
            println!("Left button");
        }

        if mouse.is_pressed(KeyCode::BtnRight) {
            println!("Right button");
        }

        let scroll = mouse.take_scroll();
        if scroll.x != 0.0 || scroll.y != 0.0 {
            println!("Scrolled {:.2}, {:.2}", scroll.x, scroll.y);
        }

        thread::sleep(Duration::from_millis(20));
    }
}
