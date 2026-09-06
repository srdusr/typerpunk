use std::time::Instant;
use serde::{Deserialize, Serialize};
use crate::types::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Platform {
    Desktop,
    Web,
    Mobile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameMode {
    Normal,
    Programming,
    Security,
    Multiplayer,
    Zen,
    Time(u64),
    Words(usize),
    Quote,
}

impl Default for GameMode {
    fn default() -> Self {
        GameMode::Normal
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Difficulty {
    Basic,
    Intermediate,
    Advanced,
    Easy,
    Medium,
    Hard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Topic {
    General,
    Programming,
    Security,
    DataStructures,
    Algorithms,
    RedTeam,
    BlueTeam,
    Gaming,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfig {
    pub mode: GameMode,
    pub difficulty: Difficulty,
    pub topic: Topic,
    pub time_limit: Option<u64>,
    pub word_count: Option<usize>,
    pub custom_text: Option<String>,
    pub multiplayer: bool,
    pub quote_length: usize,
    pub theme: Theme,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            mode: GameMode::Normal,
            difficulty: Difficulty::Basic,
            topic: Topic::General,
            time_limit: None,
            word_count: None,
            custom_text: None,
            multiplayer: false,
            quote_length: 50,
            theme: Theme::default(),
        }
    }
}

pub trait GameModeTrait {
    fn get_mode(&self) -> GameMode;
    fn get_difficulty(&self) -> Difficulty;
    fn get_topic(&self) -> Topic;
    fn get_time_limit(&self) -> Option<u64>;
    fn get_word_count(&self) -> Option<usize>;
    fn get_custom_text(&self) -> Option<&str>;
    fn is_multiplayer(&self) -> bool;
    fn get_quote_length(&self) -> usize;
    fn get_theme(&self) -> &Theme;
}

impl GameModeTrait for GameConfig {
    fn get_mode(&self) -> GameMode {
        self.mode
    }

    fn get_difficulty(&self) -> Difficulty {
        self.difficulty
    }

    fn get_topic(&self) -> Topic {
        self.topic
    }

    fn get_time_limit(&self) -> Option<u64> {
        self.time_limit
    }

    fn get_word_count(&self) -> Option<usize> {
        self.word_count
    }

    fn get_custom_text(&self) -> Option<&str> {
        self.custom_text.as_deref()
    }

    fn is_multiplayer(&self) -> bool {
        self.multiplayer
    }

    fn get_quote_length(&self) -> usize {
        self.quote_length
    }

    fn get_theme(&self) -> &Theme {
        &self.theme
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    text: String,
    input: String,
    #[serde(skip)]
    start_time: Option<Instant>,
    is_started: bool,
    is_finished: bool,
    error_positions: Vec<usize>,
    current_streak: u32,
    best_streak: u32,
    theme: Theme,
    correct_positions: Vec<bool>,
    pub total_mistakes: u32,
    total_errors_made: u32,
    last_input_length: usize,
    total_characters_typed: u32,
    total_correct_characters: u32,
}

impl Game {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            input: String::new(),
            start_time: None,
            is_started: false,
            is_finished: false,
            error_positions: Vec::new(),
            current_streak: 0,
            best_streak: 0,
            theme: Theme::default(),
            correct_positions: Vec::new(),
            total_mistakes: 0,
            total_errors_made: 0,
            last_input_length: 0,
            total_characters_typed: 0,
            total_correct_characters: 0,
        }
    }

    pub fn set_text(&mut self, text: String) {
        self.text = text;
        self.reset();
    }

    pub fn get_text(&self) -> String {
        self.text.clone()
    }

    pub fn get_input(&self) -> String {
        self.input.clone()
    }

    pub fn start(&mut self) {
        self.is_started = true;
        self.start_time = Some(Instant::now());
    }

    pub fn handle_input(&mut self, input: &str) -> Result<(), String> {
        if self.is_finished() {
            return Ok(());
        }
        
        // Validate UTF-8 only
        let input_str = match std::str::from_utf8(input.as_bytes()) {
            Ok(s) => s.to_string(),
            Err(_) => return Err("Invalid UTF-8 input".to_string()),
        };
        
        // Update input
        self.input = input_str;
        
        // Update game state
        self.update_game_state();
        Ok(())
    }

    pub fn is_finished(&self) -> bool {
        self.is_finished
    }

    pub fn get_error_positions(&self) -> Vec<usize> {
        self.error_positions.clone()
    }

    pub fn get_current_streak(&self) -> u32 {
        self.current_streak
    }

    pub fn get_best_streak(&self) -> u32 {
        self.best_streak
    }

    pub fn get_theme(&self) -> Theme {
        self.theme
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn get_wpm(&self) -> f64 {
        if let Some(start_time) = self.start_time {
            let elapsed = start_time.elapsed().as_secs_f64();
            if elapsed > 0.0 {
                let words = self.input.len() as f64 / 5.0;
                return (words * 60.0) / elapsed;
            }
        }
        0.0
    }

    pub fn get_stats(&self) -> Result<(f64, u32), String> {
        let accuracy = self.get_accuracy();
        let mistakes = self.get_total_mistakes();
        Ok((accuracy, mistakes))
    }

    pub fn get_stats_and_input(&self) -> Result<(String, f64, u32), String> {
        let (accuracy, mistakes) = self.get_stats()?;
        Ok((self.input.clone(), accuracy, mistakes))
    }

    pub fn get_accuracy(&self) -> f64 {
        if self.total_characters_typed == 0 {
            return 100.0;
        }
        
        let accuracy = (self.total_correct_characters as f64 / self.total_characters_typed as f64) * 100.0;
        accuracy.max(0.0).min(100.0)
    }

    pub fn get_total_mistakes(&self) -> u32 {
        // Return total errors made, not current mistakes
        self.total_errors_made
    }

    pub fn get_time_elapsed(&self) -> f64 {
        if let Some(start_time) = self.start_time {
            start_time.elapsed().as_secs_f64()
        } else {
            0.0
        }
    }

    fn reset(&mut self) {
        self.input.clear();
        self.start_time = None;
        self.is_started = false;
        self.is_finished = false;
        self.error_positions.clear();
        self.current_streak = 0;
        self.best_streak = 0;
        self.correct_positions = vec![false; self.text.len()];
        self.total_mistakes = 0;
        self.total_errors_made = 0;
        self.last_input_length = 0;
        self.total_characters_typed = 0;
        self.total_correct_characters = 0;
    }

    pub fn can_backspace(&self) -> bool {
        !self.is_finished && !self.input.is_empty()
    }

    pub fn can_ctrl_backspace(&self) -> bool {
        !self.is_finished && !self.input.is_empty()
    }

    pub fn handle_backspace(&mut self, ctrl: bool) -> Result<bool, String> {
        if !self.can_backspace() {
            return Ok(false);
        }

        let mut new_input = self.input.clone();

        if ctrl {
            // Standard word-backward delete: skip any trailing whitespace
            // first (e.g. cursor sitting right after a space you just typed),
            // then skip back over the word before it.
            let chars: Vec<char> = new_input.chars().collect();
            let mut end = chars.len();
            while end > 0 && chars[end - 1].is_whitespace() {
                end -= 1;
            }
            let mut word_start = end;
            while word_start > 0 && !chars[word_start - 1].is_whitespace() {
                word_start -= 1;
            }

            // No clamp to the current word here, deliberately. This used to
            // refuse whenever the word behind the cursor was already
            // finished and correct, which meant that immediately after
            // typing a word and its space - the commonest state there is -
            // Ctrl+Backspace did nothing at all, while one keystroke earlier
            // it deleted the whole word. The terminal client has always
            // deleted the word outright here
            // (App::handle_backspace_with_rules), so the restriction was
            // also a difference between the two clients for the same key.
            // Plain Backspace keeps its own rule; this is the word key, and
            // a word key that silently does nothing reads as broken.
            if word_start >= chars.len() {
                return Ok(false);
            }
            new_input = chars[..word_start].iter().collect();
        } else {
            // Regular backspace: delete one character. Counted in
            // characters, not bytes - the position is compared against
            // get_current_word_start, which is a character index.
            let last = new_input.chars().count() - 1;
            if !self.can_backspace_to_position(last) {
                return Ok(false);
            }
            new_input.pop();
        }

        self.input = new_input;
        self.update_game_state();
        Ok(true)
    }

    /// Check if there are any errors before a specific position
    /// Whether anything typed before `position` (a character index) does not
    /// match the passage.
    ///
    /// Counted in characters throughout. This compared `String::len()`,
    /// which is bytes, against character indices, so on any passage holding
    /// a multi-byte character - the quote packs are full of curly
    /// apostrophes and dashes - the comparison stopped short and errors past
    /// that point were not seen.
    fn has_errors_before_position(&self, position: usize) -> bool {
        self.input
            .chars()
            .zip(self.text.chars())
            .take(position)
            .any(|(input_char, text_char)| input_char != text_char)
    }

    /// Check if backspace is allowed to a specific position
    /// Returns true if:
    /// 1. We're in the current word (can always backspace within current word)
    /// 2. There are errors in previous words (can backspace to fix them)
    /// `target_pos` is a character index, matching get_current_word_start.
    fn can_backspace_to_position(&self, target_pos: usize) -> bool {
        if target_pos >= self.input.chars().count() {
            return false;
        }

        // Always allow backspace within the current word
        let current_word_start = self.get_current_word_start();
        if target_pos >= current_word_start {
            return true;
        }

        // An uncorrected mistake anywhere before the target is what earns the
        // right to reach back past the current word.
        self.has_errors_before_position(target_pos + 1)
    }

    /// Get the start position of the current word
    /// Where the region the typist may still edit begins.
    ///
    /// Trailing whitespace counts as part of it. Without that, a space that
    /// has just been typed sits outside the editable region and cannot be
    /// deleted by any key: the word before it is finished and correct, so
    /// the rule protects it, and the "current word" is empty. Typing two
    /// spaces made the inconsistency visible - the second was deletable and
    /// the first was not.

    /// Where plain Backspace may still reach back to.
    ///
    /// Typing the space after a word is what commits it: from that point the
    /// position sits before this boundary and Backspace refuses, which is
    /// the rule that stops a correct word being re-edited. That also makes
    /// the space itself undeletable, which looks like an oversight and is
    /// not - it is the wall the rule is built on. Ctrl+Backspace does not
    /// consult this at all; it is the word key and deletes regardless.
    fn get_current_word_start(&self) -> usize {
        let mut word_start = 0;
        let mut in_word = false;
        for (i, c) in self.input.chars().enumerate() {
            if c.is_whitespace() {
                if in_word { word_start = i + 1; }
                in_word = false;
            } else {
                in_word = true;
            }
        }
        word_start
    }

    fn update_game_state(&mut self) {
        self.error_positions.clear();

        // Everything here counts CHARACTERS, never bytes. It used to mix the
        // two: `total_characters_typed` accumulated `self.input.len()` deltas
        // (a byte count) while `total_correct_characters` only incremented
        // when a char index reached `last_input_length` (that same byte
        // count). On ASCII the two are equal and it worked. On any text with
        // multi-byte characters the byte count outruns the char index, so the
        // correct-character counter never advanced and accuracy collapsed --
        // a Spanish passage reported 6% while every character matched. The
        // old byte slicing (`&self.input[..n]`) would also panic outright if
        // `n` ever landed inside a multi-byte character.
        let input_chars: Vec<char> = self.input.chars().collect();
        let text_chars: Vec<char> = self.text.chars().collect();

        let mut current_mistakes = 0;
        let mut current_streak = 0;
        let mut best_streak = 0;

        let new_chars_typed = input_chars.len().saturating_sub(self.last_input_length);
        self.total_characters_typed += new_chars_typed as u32;

        let compared = input_chars.len().min(text_chars.len());
        for i in 0..compared {
            if input_chars[i] == text_chars[i] {
                current_streak += 1;
                best_streak = best_streak.max(current_streak);
                // Only positions newly reached this update count toward the
                // lifetime totals, or every keystroke would re-score the
                // whole input from the start.
                if i >= self.last_input_length {
                    self.total_correct_characters += 1;
                }
            } else {
                current_mistakes += 1;
                current_streak = 0;
                self.error_positions.push(i);
                if i >= self.last_input_length {
                    self.total_errors_made += 1;
                }
            }
        }

        // Anything typed past the end of the passage is a mistake too.
        if input_chars.len() > text_chars.len() {
            current_mistakes += (input_chars.len() - text_chars.len()) as u32;
            if input_chars.len() > self.last_input_length {
                let prev_extra = self.last_input_length.saturating_sub(text_chars.len());
                let curr_extra = input_chars.len() - text_chars.len();
                let new_extra = curr_extra.saturating_sub(prev_extra);
                if new_extra > 0 {
                    self.total_errors_made += new_extra as u32;
                }
            }
        }

        self.total_mistakes = current_mistakes;
        self.current_streak = current_streak as u32;
        self.best_streak = best_streak as u32;
        self.last_input_length = input_chars.len();

        // Length-only: an uncorrected mistake anywhere in the input must
        // still let the test end once you've reached the end of the text,
        // exactly like every other typing-test engine (errors are scored via
        // accuracy, not something that blocks completion). Requiring an
        // exact match here meant a single uncorrected typo anywhere in the
        // text - not just the last character - made the test unfinishable:
        // the frontend caps input at text.len(), so once you hit that length
        // with any mismatch left in place, you can't type further and
        // is_finished() would never become true.
        let is_complete = !input_chars.is_empty() && input_chars.len() >= text_chars.len();
        self.is_finished = is_complete;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Regression: accuracy used to be computed by comparing a character index
    // against a byte-length counter, so any multi-byte character sent it to
    // near zero even when every keystroke was correct.
    #[test]
    fn accuracy_is_correct_for_multibyte_text() {
        let mut game = Game::new();
        game.set_text("años después".to_string());
        game.start();
        game.handle_input("años después").unwrap();
        assert_eq!(game.get_accuracy(), 100.0, "every character matched");
        assert_eq!(game.get_total_mistakes(), 0);
        assert!(game.is_finished(), "reaching the end must finish the test");
    }

    #[test]
    fn multibyte_mistakes_are_counted_by_character() {
        let mut game = Game::new();
        game.set_text("años".to_string());
        game.start();
        // Four characters typed, one of them wrong -> 75%, not a byte-derived
        // figure (the passage is five bytes long).
        game.handle_input("anos").unwrap();
        assert_eq!(game.get_accuracy(), 75.0);
    }

    #[test]
    fn test_backspace_within_current_word() {
        let mut game = Game::new();
        game.set_text("Hello world".to_string());
        game.handle_input("Hello").unwrap();
        
        // Should be able to backspace within current word
        assert!(game.handle_backspace(false).unwrap());
        assert_eq!(game.get_input(), "Hell");
    }

    #[test]
    fn test_backspace_to_previous_word_with_error() {
        let mut game = Game::new();
        // Longer than the typed input - typing exactly text.len() characters
        // finishes the game (see test_game_completion_detection), which
        // blocks backspace entirely. Mid-test, not-yet-complete input is also
        // the only way this scenario happens for a real user.
        game.set_text("Hello world today".to_string());
        game.handle_input("Hallo world").unwrap(); // "Hallo" has an error

        // Should be able to backspace to fix the error in previous word
        assert!(game.handle_backspace(false).unwrap());
        assert_eq!(game.get_input(), "Hallo worl");

        // Should be able to backspace more to fix the error
        assert!(game.handle_backspace(false).unwrap());
        assert_eq!(game.get_input(), "Hallo wor");
    }

    #[test]
    fn test_backspace_to_previous_word_without_error() {
        let mut game = Game::new();
        game.set_text("Hello world".to_string());
        game.handle_input("Hello world").unwrap(); // No errors
        
        // Should not be able to backspace to previous word when no errors
        let initial_input = game.get_input();
        assert!(!game.handle_backspace(false).unwrap());
        assert_eq!(game.get_input(), initial_input);
    }

    #[test]
    fn test_ctrl_backspace() {
        // Longer than the typed input in each case below - see the comment
        // on test_backspace_to_previous_word_with_error for why.
        let mut game = Game::new();
        game.set_text("Hello world test today".to_string());
        game.handle_input("Hallo world test").unwrap(); // "Hallo" has an error

        // Ctrl+backspace should delete the current word since there are errors before it
        assert!(game.handle_backspace(true).unwrap());
        assert_eq!(game.get_input(), "Hallo world ");

        // With no errors and the cursor just past a completed word, this
        // used to refuse. That was the reported bug: one keystroke earlier,
        // at "Hello world test", the same key deleted the whole word, and
        // typing the space made it do nothing at all. The terminal client
        // never had the restriction either. Ctrl+Backspace is the word key
        // and now always removes the trailing whitespace and the word before
        // it, whether or not anything is mistyped.
        let mut game2 = Game::new();
        game2.set_text("Hello world test today".to_string());
        game2.handle_input("Hello world test ").unwrap(); // No errors

        assert!(game2.handle_backspace(true).unwrap());
        assert_eq!(game2.get_input(), "Hello world ");

        // Plain Backspace keeps its own rule, and it is a different one: the
        // space that commits a word is the wall, so with nothing mistyped it
        // refuses rather than letting a correct word be re-edited. Asserted
        // here so the two keys cannot silently converge again.
        let mut game2b = Game::new();
        game2b.set_text("Hello world test today".to_string());
        game2b.handle_input("Hello world test ").unwrap();
        assert!(!game2b.handle_backspace(false).unwrap());
        assert_eq!(game2b.get_input(), "Hello world test ");

        // Test going back to previous word with errors
        let mut game3 = Game::new();
        game3.set_text("Hello world test today".to_string());
        game3.handle_input("Hallo world test").unwrap(); // "Hallo" has an error

        // Should be able to ctrl+backspace to go back to the word with error
        assert!(game3.handle_backspace(true).unwrap());
        assert_eq!(game3.get_input(), "Hallo world ");

        // Should be able to ctrl+backspace again to go back further, since
        // the error in "Hallo" is still uncorrected - this was asserting
        // the same "Hallo world " value as the press above it (a copy-paste
        // leftover), which would mean this second press did nothing despite
        // reporting success.
        assert!(game3.handle_backspace(true).unwrap());
        assert_eq!(game3.get_input(), "Hallo ");
    }

    #[test]
    fn test_game_completion_detection() {
        let mut game = Game::new();
        game.set_text("Hello world".to_string());
        
        // Should not be finished initially
        assert!(!game.is_finished());
        
        // Should be finished when text is completed
        game.handle_input("Hello world").unwrap();
        assert!(game.is_finished());
        
        // Should be finished even with extra spaces (but we can't input more than text length)
        let mut game2 = Game::new();
        game2.set_text("Hello world".to_string());
        game2.handle_input("Hello world").unwrap();
        assert!(game2.is_finished());
    }

    #[test]
    fn test_error_counting() {
        let mut game = Game::new();
        // Longer than every input below - reaching text.len() characters
        // finishes the game (see test_game_completion_detection), which
        // stops handle_input from processing anything further.
        game.set_text("Hello world today".to_string());

        // Type with errors
        game.handle_input("Hallo world").unwrap(); // "Hallo" has an error
        println!("After first error: total_errors_made = {}", game.total_errors_made);
        assert_eq!(game.get_total_mistakes(), 1); // Should count the error

        // Correct the error
        game.handle_input("Hello world").unwrap(); // Corrected
        println!("After correction: total_errors_made = {}", game.total_errors_made);
        assert_eq!(game.get_total_mistakes(), 1); // Should still show 1 error (total made)

        // Make another error by typing extra characters
        game.handle_input("Hello worldx").unwrap(); // Extra character
        println!("After second error: total_errors_made = {}", game.total_errors_made);
        assert_eq!(game.get_total_mistakes(), 2); // Should now show 2 total errors
    }

    #[test]
    fn test_ctrl_backspace_one_error_word_at_a_time() {
        let mut game = Game::new();
        // Longer than the typed input - see test_backspace_to_previous_word_with_error.
        game.set_text("foo bar baz qux end".to_string());
        game.handle_input("fao bar bzz qux").unwrap(); // errors in 'fao' and 'bzz'

        // First press deletes 'qux' - the word currently being typed, always
        // allowed regardless of errors since it's not "reaching back" into a
        // completed word.
        assert!(game.handle_backspace(true).unwrap());
        assert_eq!(game.get_input(), "fao bar bzz ");

        // Second press deletes 'bzz' - now the current word, same as above.
        assert!(game.handle_backspace(true).unwrap());
        assert_eq!(game.get_input(), "fao bar ");

        // Third press crosses from 'bar' back into 'fao' - allowed because
        // 'fao' has an uncorrected error.
        assert!(game.handle_backspace(true).unwrap());
        assert_eq!(game.get_input(), "fao ");
    }
}
