//! The contract between the GUI and a compositor.
//!
//! To support a new compositor: create a crate, implement [`Backend`] and
//! pick it in `crates/app/src/main.rs`. The GUI itself does not change.

use crate::{Result, Settings};

/// Things a compositor may or may not let us configure.
/// The GUI hides what a backend does not support.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    /// Space between windows.
    Gaps,
    /// Window borders and their colours.
    Borders,
    /// Rounded window corners.
    Rounding,
}

/// One implementation per compositor (Hyprland now, niri later).
///
/// `Send + Sync` because `apply` runs on a worker thread so the window never freezes.
pub trait Backend: Send + Sync {
    /// Human-readable compositor name shown in the footer.
    fn name(&self) -> &'static str;

    /// Whether this compositor can configure `feature`.
    fn supports(&self, feature: Feature) -> bool;

    /// Values the running compositor uses right now.
    fn read_current(&self) -> Result<Settings>;

    /// Writes the settings, makes the compositor load them and checks the result.
    /// On failure the previous state is restored.
    fn apply(&self, settings: &Settings) -> Result<()>;

    /// Is our file included from the user's own config?
    fn is_connected(&self) -> bool;

    /// The exact line the user has to add to their config once.
    fn connect_hint(&self) -> String;
}
