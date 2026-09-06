// Local config files for the TUI: the account's saved personal-access token,
// and what the Settings screen changes plus the tally the Stats screen shows.
// A terminal app has no cookie jar and no localStorage, so all of it lives in
// the OS config dir the way any other CLI tool's saved state would.
//
// Two files, not one. The token is a credential and the rest is not, so a
// user can delete the credential without losing their settings, and can copy
// their settings between machines without carrying a token with them.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use typerpunk_core::app::{LocalStats, TuiSettings};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuthConfig {
    pub token: Option<String>,
    pub username: Option<String>,
}

/// Everything that is not a credential.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PrefsConfig {
    #[serde(default)]
    pub settings: TuiSettings,
    #[serde(default)]
    pub stats: LocalStats,
}

fn config_dir() -> Option<PathBuf> {
    let mut dir = dirs::config_dir()?;
    dir.push("typerpunk");
    Some(dir)
}

fn config_path() -> Option<PathBuf> {
    Some(config_dir()?.join("cli_auth.json"))
}

fn prefs_path() -> Option<PathBuf> {
    Some(config_dir()?.join("cli_prefs.json"))
}

/// Writes `contents` to `path`, creating the directory if it is not there.
/// Every failure is ignored on purpose: a config file that cannot be written
/// is a reason to lose a preference, never a reason to stop the app.
fn write_file(path: PathBuf, contents: String) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&path, contents);
}

pub fn load() -> AuthConfig {
    let Some(path) = config_path() else { return AuthConfig::default() };
    let Ok(raw) = std::fs::read_to_string(&path) else { return AuthConfig::default() };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save(config: &AuthConfig) {
    let Some(path) = config_path() else { return };
    if let Ok(json) = serde_json::to_string_pretty(config) {
        write_file(path, json);
    }
}

/// Defaults on a first run, and on a file that has been corrupted - a
/// preference file is not worth an error message at startup.
pub fn load_prefs() -> PrefsConfig {
    let Some(path) = prefs_path() else { return PrefsConfig::default() };
    let Ok(raw) = std::fs::read_to_string(&path) else { return PrefsConfig::default() };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_prefs(prefs: &PrefsConfig) {
    let Some(path) = prefs_path() else { return };
    if let Ok(json) = serde_json::to_string_pretty(prefs) {
        write_file(path, json);
    }
}

pub fn server_url() -> String {
    std::env::var("TYPERPUNK_SERVER_URL").unwrap_or_else(|_| "http://localhost:8787".to_string())
}

/// Same host as server_url(), just ws:// (or wss:// if the HTTP base was
/// already secured) instead of http(s):// - for the multiplayer WebSocket.
pub fn server_ws_url() -> String {
    let http = server_url();
    if let Some(rest) = http.strip_prefix("https://") {
        format!("wss://{rest}")
    } else if let Some(rest) = http.strip_prefix("http://") {
        format!("ws://{rest}")
    } else {
        format!("ws://{http}")
    }
}
