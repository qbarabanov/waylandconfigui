//! One error type for the whole workspace, so `?` works across crates.

use std::fmt;

/// Shorthand used by every crate in the workspace.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong. Messages are shown to the user, so keep them plain.
#[derive(Debug)]
pub enum Error {
    /// A file could not be read or written.
    Io(std::io::Error),
    /// Text from a file or from the compositor could not be understood.
    Parse(String),
    /// An external command (for example `hyprctl`) failed.
    Command(String),
    /// The compositor rejected the new configuration; it was rolled back.
    Rejected(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "file error: {e}"),
            Error::Parse(m) => write!(f, "cannot parse: {m}"),
            Error::Command(m) => write!(f, "command failed: {m}"),
            Error::Rejected(m) => write!(f, "Hyprland rejected the config (rolled back): {m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
