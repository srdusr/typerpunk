//! The colours the browser paints with, so the two clients look like one
//! product rather than two things that happen to share a name.
//!
//! Every value here is a token from the default theme in web/src/styles.css,
//! written as hex bytes so it can be compared against the stylesheet without
//! converting anything first. They were previously float literals scattered
//! across five files, which is how they drifted: the accent was one byte off
//! the web's, the caret was yellow where the web's is green, and two greys
//! matched no token at all.

use bevy::prelude::Color;

/// --primary-color, and the same value as --correct-color and --caret-color.
pub const PRIMARY: Color = Color::srgb_u8(0x00, 0xff, 0x9d);
/// --error-color.
pub const ERROR: Color = Color::srgb_u8(0xca, 0x47, 0x54);
/// --neutral-color: text not yet typed.
pub const NEUTRAL: Color = Color::srgb_u8(0x64, 0x66, 0x69);
/// --sub-color: labels and secondary text.
pub const SUB: Color = Color::srgb_u8(0x8b, 0x8e, 0x92);
/// --background-color.
pub const BACKGROUND: Color = Color::srgb_u8(0x00, 0x00, 0x00);

/// A layer that exists but has not been reached. The browser has no token
/// for this, because nothing there draws one, so it is defined here rather
/// than borrowed from a token it does not mean.
pub const INACTIVE: Color = Color::srgb_u8(0x26, 0x26, 0x2e);

/// --player-2 through --player-5.
const OPPONENTS: [Color; 4] = [
    Color::srgb_u8(0x4e, 0xa3, 0xff),
    Color::srgb_u8(0xff, 0x9f, 0x43),
    Color::srgb_u8(0xc6, 0x78, 0xdd),
    Color::srgb_u8(0xff, 0x6b, 0x8a),
];

/// The colour for one racer.
///
/// You are always the accent and opponents take the player hues in the order
/// the server lists them, which is exactly what racerColors() in
/// web/src/screens/multiplayerScreen.js does. Matching the rule rather than
/// only the palette is what makes the same person the same colour in both
/// clients, and keeps that colour from the lobby into the race.
///
/// Every non-local racer used to be one pink that was not in the palette at
/// all, so a four-player race showed one green and three identical
/// opponents.
pub fn racer(is_local: bool, opponent_index: usize) -> Color {
    if is_local {
        PRIMARY
    } else {
        OPPONENTS[opponent_index % OPPONENTS.len()]
    }
}
