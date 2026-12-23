//! Talking to the compositor through the `hyprctl` command.
//!
//! Everything goes through the [`Runner`] trait. That is what makes the rest of
//! the backend testable without Hyprland and gives us `--dry-run` for free.

use std::process::Command;

use settings_core::{Error, Result};

/// Runs `hyprctl`. A trait, so tests and `--dry-run` can replace the real program.
pub trait Runner: Send + Sync {
    fn run(&self, args: &[&str]) -> Result<String>;
}

/// The real thing: spawns `hyprctl` and returns its standard output.
pub struct Hyprctl;

impl Runner for Hyprctl {
    fn run(&self, args: &[&str]) -> Result<String> {
        let out = Command::new("hyprctl").args(args).output().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Error::Command("`hyprctl` not found. Is Hyprland installed and running?".into())
            } else {
                Error::Io(e)
            }
        })?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            let err = String::from_utf8_lossy(&out.stderr);
            Err(Error::Command(format!(
                "hyprctl {}: {}",
                args.join(" "),
                err.trim()
            )))
        }
    }
}

/// Pretends every command succeeded and prints nothing. Used by `--dry-run`.
pub struct DryRun;

impl Runner for DryRun {
    fn run(&self, _args: &[&str]) -> Result<String> {
        Ok(String::new())
    }
}
