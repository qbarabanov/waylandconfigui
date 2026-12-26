//! Writing the Lua file safely: backup, write, reload, check, roll back.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use settings_core::{atomic_write, Error, Result};

use crate::ipc::Runner;

/// Borrowed pieces needed to apply one config: how to run commands and where the file lives.
pub struct Applier<'a, R: Runner> {
    pub runner: &'a R,
    pub lua_path: &'a Path,
}

impl<R: Runner> Applier<'_, R> {
    /// Output of `hyprctl configerrors` (empty when the config is clean).
    fn config_errors(&self) -> Result<String> {
        Ok(self.runner.run(&["configerrors"])?.trim().to_owned())
    }

    /// `waylandconfigui.lua.bak`: the previous version, kept for the user.
    fn backup_path(&self) -> PathBuf {
        let mut p = self.lua_path.as_os_str().to_owned();
        p.push(".bak");
        PathBuf::from(p)
    }

    /// Puts the previous file back (or removes ours if there was none) and reloads.
    /// Errors are ignored on purpose: we are already on the failure path.
    fn restore(&self, previous: &Option<Vec<u8>>) {
        let _ = match previous {
            Some(data) => atomic_write(self.lua_path, data),
            None => fs::remove_file(self.lua_path).map_err(Error::from),
        };
        let _ = self.runner.run(&["reload"]);
    }

    /// Writes `lua`, reloads Hyprland and verifies that no *new* config errors appeared.
    #[cfg(test)]
    pub fn write_and_reload(&self, lua: &str) -> Result<()> {
        self.update(|_| Ok(lua.to_owned()))
    }

    /// Build the update from the exact bytes used for backup and rollback.
    pub fn update(&self, build: impl FnOnce(Option<&[u8]>) -> Result<String>) -> Result<()> {
        let errors_before = self.config_errors()?;
        let previous = match fs::read(self.lua_path) {
            Ok(data) => Some(data),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.into()),
        };
        let lua = build(previous.as_deref())?;
        if let Some(old) = &previous {
            atomic_write(&self.backup_path(), old)?;
        }

        atomic_write(self.lua_path, lua.as_bytes())?;
        if let Err(e) = self.runner.run(&["reload"]) {
            self.restore(&previous);
            return Err(e);
        }

        let errors_after = match self.config_errors() {
            Ok(e) => e,
            Err(e) => {
                self.restore(&previous);
                return Err(e);
            }
        };
        // configerrors lists all current errors. Old errors can disappear or
        // change order. Count repeated lines so a new duplicate still fails.
        let mut existing = HashMap::new();
        for line in errors_before.lines() {
            *existing.entry(line).or_insert(0usize) += 1;
        }
        let has_new_errors = errors_after.lines().any(|line| {
            let count = existing.entry(line).or_default();
            if *count == 0 {
                return true;
            }
            *count -= 1;
            false
        });
        if has_new_errors {
            self.restore(&previous);
            return Err(Error::Rejected(errors_after));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Fake hyprctl: returns scripted `configerrors` answers and records commands.
    struct Fake {
        errors: Mutex<Vec<&'static str>>,
        log: Mutex<Vec<String>>,
    }

    impl Fake {
        fn new(errors: Vec<&'static str>) -> Self {
            Self {
                errors: Mutex::new(errors),
                log: Mutex::new(vec![]),
            }
        }
    }

    impl Runner for Fake {
        fn run(&self, args: &[&str]) -> Result<String> {
            self.log.lock().unwrap().push(args.join(" "));
            if args == ["configerrors"] {
                let mut e = self.errors.lock().unwrap();
                return Ok(if e.len() > 1 { e.remove(0) } else { e[0] }.to_owned());
            }
            Ok(String::new())
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("wcg-apply-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.join("waylandconfigui.lua")
    }

    #[test]
    fn success_keeps_new_file_and_makes_backup() {
        let path = temp("ok");
        fs::write(&path, "old").unwrap();
        let fake = Fake::new(vec![""]);
        Applier {
            runner: &fake,
            lua_path: &path,
        }
        .write_and_reload("new")
        .unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(
            fs::read_to_string(path.with_extension("lua.bak")).unwrap(),
            "old"
        );
    }

    #[test]
    fn new_errors_roll_back() {
        let path = temp("bad");
        fs::write(&path, "old").unwrap();
        let fake = Fake::new(vec!["", "line 3: bad option"]);
        let err = Applier {
            runner: &fake,
            lua_path: &path,
        }
        .write_and_reload("new")
        .unwrap_err();
        assert!(matches!(err, Error::Rejected(_)));
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
    }

    #[test]
    fn rollback_without_previous_file_removes_it() {
        let path = temp("first");
        let fake = Fake::new(vec!["", "boom"]);
        assert!(Applier {
            runner: &fake,
            lua_path: &path
        }
        .write_and_reload("new")
        .is_err());
        assert!(!path.exists());
    }

    #[test]
    fn resolving_or_reordering_errors_keeps_the_update() {
        let path = temp("resolved");
        for after in ["b\na", "a", ""] {
            let fake = Fake::new(vec!["a\nb", after]);
            Applier {
                runner: &fake,
                lua_path: &path,
            }
            .write_and_reload("new")
            .unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        }
    }

    #[test]
    fn additional_occurrence_of_an_error_rolls_back() {
        let path = temp("duplicate");
        let fake = Fake::new(vec!["a", "a\na"]);
        let result = Applier {
            runner: &fake,
            lua_path: &path,
        }
        .write_and_reload("new");
        assert!(matches!(result, Err(Error::Rejected(_))));
        assert!(!path.exists());
    }

    #[test]
    fn old_errors_do_not_cause_rollback() {
        let path = temp("preexisting");
        let fake = Fake::new(vec!["user config warning"]);
        Applier {
            runner: &fake,
            lua_path: &path,
        }
        .write_and_reload("new")
        .unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    }
}
