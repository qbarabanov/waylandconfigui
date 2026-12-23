//! Compositor-independent part of WaylandConfiGui.
//!
//! This crate knows nothing about Hyprland or about the GUI. It holds:
//!
//! - [`Settings`]: the one data model every part of the app agrees on;
//! - [`Backend`]: the trait a compositor implements (Hyprland now, niri later);
//! - storage helpers (config directory, atomic writes, settings/prefs files);
//! - the community store model and its strict parser ([`parse_index`]).
//!
//! Dependency direction: `app -> backends -> core`. Core never depends on them.

mod backend;
mod error;
mod input;
mod settings;
mod storage;
mod store;

pub use backend::{Backend, Feature};
pub use error::{Error, Result};
pub use input::{InputSettings, ACCEL_PROFILES, SCROLL_METHODS, TAP_BUTTON_MAPS};
pub use settings::{Layout, Prefs, Rgb, Settings};
pub use storage::{atomic_write, config_dir, load_prefs, load_settings, save_prefs, save_settings};
pub use store::{parse_index, StoreEntry};
