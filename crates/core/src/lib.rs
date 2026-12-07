pub mod config;
pub mod custom_text;
pub mod game;
pub mod stats;
pub mod text;
pub mod types;
pub mod words;

#[cfg(feature = "tui")]
pub mod app;
#[cfg(feature = "tui")]
pub mod input;
#[cfg(feature = "tui")]
pub mod ui;
#[cfg(feature = "tui")]
pub mod theme;

#[cfg(feature = "multiplayer")]
pub mod multiplayer;

#[cfg(feature = "wasm")]
pub mod wasm;

#[cfg(target_arch = "wasm32")]
pub use wasm::TyperPunkGame;
/// Passages generated from the source packs at build time.
pub const BUNDLED_TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/texts.json"));
