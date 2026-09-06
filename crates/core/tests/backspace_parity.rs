//! The two clients must answer the same keystroke the same way.
//!
//! The web client goes through Game::handle_backspace and the terminal
//! client through App's own copy of the rules. They are deliberately
//! separate implementations, so nothing but a test keeps them in step -
//! Ctrl+Backspace once did nothing in the browser in a state where Ctrl+W
//! deleted the word in the terminal.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use typerpunk_core::app::{App, State};
use typerpunk_core::game::Game;
use typerpunk_core::text::Text;

const PASSAGE: &str = "the quick brown fox";

fn web_after_ctrl_backspace(typed: &str) -> String {
    let mut game = Game::new();
    game.set_text(PASSAGE.to_string());
    game.handle_input(typed).unwrap();
    game.handle_backspace(true).unwrap();
    game.get_input()
}

fn tui_after_ctrl_w(typed: &str) -> String {
    let mut app = App::new().expect("app");
    app.state = State::TypingGame;
    // current_text() prefers the multiplayer passage over every other
    // source, so this fixes the text without touching the bundled dataset.
    app.mp_race_text = Some(Text {
        content: PASSAGE.to_string(),
        source: String::new(),
        language: String::new(),
        category: String::new(),
    });
    app.input = typed.to_string();
    // Ctrl+W is the terminal's word-delete, the same key the browser spells
    // Ctrl+Backspace.
    app.handle_input(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL));
    app.get_input().to_string()
}

#[test]
fn ctrl_backspace_agrees_between_clients() {
    for typed in [
        "the quick",   // mid-passage, cursor at the end of a word
        "the quick ",  // the space that commits the word has been typed
        "the qu",      // part way through a word
        "the ",        // one word and its space
        "the",         // one word, uncommitted
        "the  quick",  // two spaces between words
    ] {
        let web = web_after_ctrl_backspace(typed);
        let tui = tui_after_ctrl_w(typed);
        assert_eq!(web, tui, "clients disagree after Ctrl+Backspace on {typed:?}");
    }
}

#[test]
fn ctrl_backspace_always_reaches_the_word_start() {
    // The reported bug: with the committing space typed, the browser left
    // the input untouched instead of deleting back past the word.
    assert_eq!(web_after_ctrl_backspace("the quick "), "the ");
    assert_eq!(tui_after_ctrl_w("the quick "), "the ");
    // And one keystroke earlier it must still do the same thing.
    assert_eq!(web_after_ctrl_backspace("the quick"), "the ");
    assert_eq!(tui_after_ctrl_w("the quick"), "the ");
}
