use super::protocol::{Input, Parser, read_sequence};
use super::*;

fn read(state: &mut State, sent: &str) {
    let mut parser = Parser::default();
    for byte in sent.bytes() {
        if let Some(Input::Sequence(sequence)) = parser.next(byte) {
            read_sequence(&sequence, state);
        }
    }
}

#[test]
fn sequences_are_found_however_they_are_cut_up() {
    let mut parser = Parser::default();
    let mut inputs =
        |sent: &str| -> Vec<Input> { sent.bytes().filter_map(|byte| parser.next(byte)).collect() };
    let sequence = |text: &str| Input::Sequence(text.to_owned());

    assert_eq!(inputs("typed\x1b[<0;1"), []);
    assert_eq!(inputs("2;3Mw\x1b[A"), [sequence("<0;12;3M"), sequence("A")]);
    // Escape, then a report
    assert_eq!(inputs("\x1b\x1b[I"), [sequence("I")]);
    assert_eq!(inputs("\x1b\x03"), [Input::Interrupt]);
}

#[test]
fn positions_are_in_cells_and_stay_inside() {
    let size = Size {
        columns: 80,
        rows: 24,
        width: 800,
        height: 480,
    };
    let position = |column, row| MousePosition { column, row };
    assert_eq!(size.position((12, 2), false), position(12.5, 2.5));
    assert_eq!(size.position((124, 49), true), position(12.45, 2.475));
    assert_eq!(size.position((-7, 9000), true), position(0.05, 23.975));
}

#[test]
fn buttons_are_pressed_until_released() {
    let mut state = State::default();
    // Right with Ctrl held, and back
    read(&mut state, "\x1b[<18;10;5M\x1b[<128;10;5M");
    assert_eq!(state.at, Some((9, 4)));
    assert!(state.is_pressed(KeyCode::BtnRight) && state.is_pressed(KeyCode::BtnSide));

    // A quick click lasts until the next update
    read(&mut state, "\x1b[<0;10;5M\x1b[<0;10;5m");
    assert!(state.is_pressed(KeyCode::BtnLeft));
    state.next_update();
    assert!(!state.is_pressed(KeyCode::BtnLeft) && state.is_pressed(KeyCode::BtnRight));

    // Moving with none held, after missed releases
    read(&mut state, "\x1b[<35;10;5M");
    assert!(!state.is_pressed(KeyCode::BtnRight));
}

#[test]
fn scrolling_and_leaving() {
    let mut state = State::default();
    read(
        &mut state,
        "\x1b[<65;1;1M\x1b[<65;1;1M\x1b[<64;1;1M\x1b[<66;1;1M",
    );
    assert_eq!(state.scrolled, MouseScroll { x: -1.0, y: 1.0 });
    read(&mut state, "\x1b[<288;1;1M");
    assert_eq!(state.at, None);
}
