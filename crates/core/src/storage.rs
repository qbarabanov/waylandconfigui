//! Where files live and how they are written.
//!
//! - `~/.config/waylandconfigui/settings.toml`: last settings (a fallback when
//!   the compositor cannot be read);
//! - `~/.config/waylandconfigui/prefs.toml`: theme and language of the app.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{Error, Prefs, Result, Settings};

/// `$XDG_CONFIG_HOME` or `~/.config`.
pub fn config_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join(".config")
}

/// Writes `data` to a temporary file next to `path`, then renames it over `path`,
/// so a crash can never leave a half-written file.
pub fn atomic_write(path: &Path, data: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Reads a text file; a missing file is `Ok(None)`, any other failure is an error.
fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Loads saved settings. Values are clamped, so a hand-edited file cannot do harm.
pub fn load_settings(path: &Path) -> Result<Option<Settings>> {
    match read_optional(path)? {
        None => Ok(None),
        Some(text) => toml::from_str::<Settings>(&text)
            .map(|s| Some(s.clamped()))
            .map_err(|e| Error::Parse(format!("{}: {e}", path.display()))),
    }
}

pub fn save_settings(path: &Path, settings: &Settings) -> Result<()> {
    let text = toml::to_string_pretty(settings).map_err(|e| Error::Parse(e.to_string()))?;
    atomic_write(path, text.as_bytes())
}

pub fn load_prefs(path: &Path) -> Prefs {
    read_optional(path)
        .ok()
        .flatten()
        .and_then(|t| toml::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_prefs(path: &Path, prefs: &Prefs) -> Result<()> {
    let text = toml::to_string_pretty(prefs).map_err(|e| Error::Parse(e.to_string()))?;
    atomic_write(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("wcg-core-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn settings_round_trip() {
        let path = temp("rt").join("settings.toml");
        let s = Settings {
            gaps_in: 7,
            ..Settings::default()
        };
        save_settings(&path, &s).unwrap();
        assert_eq!(load_settings(&path).unwrap(), Some(s));
    }

    #[test]
    fn missing_file_is_none() {
        let path = temp("missing").join("settings.toml");
        assert_eq!(load_settings(&path).unwrap(), None);
    }

    #[test]
    fn broken_file_is_an_error() {
        let path = temp("broken").join("settings.toml");
        atomic_write(&path, b"gaps_in = \"abc\"").unwrap();
        assert!(load_settings(&path).is_err());
    }
}
