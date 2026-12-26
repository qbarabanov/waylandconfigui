//! Merge changes into our own generated Lua table. Never evaluate Lua or
//! reconstruct untouched values from the editor's simplified view.
use std::collections::BTreeMap;

use settings_core::{Error, Result, Settings};

use crate::lua::{render, HEADER};

type Entries = BTreeMap<Vec<String>, String>;

fn invalid() -> Error {
    Error::Parse("Unrecognized waylandconfigui.lua. Move it aside before applying changes.".into())
}

/// Only the nested assignment format emitted by this app is supported.
fn entries(text: &str) -> Result<Entries> {
    let body = text
        .strip_prefix(HEADER)
        .and_then(|s| s.strip_prefix("hl.config({\n"))
        .and_then(|s| s.strip_suffix("})\n"))
        .ok_or_else(invalid)?;
    let mut path = Vec::new();
    let mut result = Entries::new();
    for line in body.lines() {
        let line = line.trim();
        if line == "}," {
            path.pop().ok_or_else(invalid)?;
            continue;
        }
        let (key, value) = line.split_once(" = ").ok_or_else(invalid)?;
        if key.is_empty() || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return Err(invalid());
        }
        path.push(key.to_owned());
        if value == "{" {
            continue;
        }
        let value = value.strip_suffix(',').ok_or_else(invalid)?;
        // Older versions put both animation flags on a single line.
        if key == "animations" && path.len() == 1 {
            let (enabled, wrap) = value
                .strip_prefix("{ enabled = ")
                .and_then(|s| s.strip_suffix(" }"))
                .and_then(|s| s.split_once(", workspace_wraparound = "))
                .ok_or_else(invalid)?;
            for (name, flag) in [("enabled", enabled), ("workspace_wraparound", wrap)] {
                let flag = flag.parse::<bool>().map_err(|_| invalid())?;
                result.insert(vec![key.into(), name.into()], flag.to_string());
            }
        } else if path.len() < 2 || result.insert(path.clone(), value.into()).is_some() {
            return Err(invalid());
        }
        path.pop();
    }
    if !path.is_empty() {
        return Err(invalid());
    }
    Ok(result)
}

fn module(values: Entries) -> String {
    use std::fmt::Write;
    let mut text = format!("{HEADER}hl.config({{\n");
    let mut open = Vec::new();
    for (mut path, value) in values {
        let key = path.pop().unwrap();
        while !path.starts_with(&open) {
            open.pop();
            writeln!(text, "{}}},", "    ".repeat(open.len() + 1)).unwrap();
        }
        for group in path.into_iter().skip(open.len()) {
            writeln!(text, "{}{group} = {{", "    ".repeat(open.len() + 1)).unwrap();
            open.push(group);
        }
        writeln!(text, "{}{key} = {value},", "    ".repeat(open.len() + 1)).unwrap();
    }
    while open.pop().is_some() {
        writeln!(text, "{}}},", "    ".repeat(open.len() + 1)).unwrap();
    }
    text.push_str("})\n");
    text
}

pub fn merge(previous: Option<&[u8]>, before: &Settings, after: &Settings) -> Result<String> {
    let mut managed = match previous {
        Some(bytes) => entries(std::str::from_utf8(bytes).map_err(|_| invalid())?)?,
        None => Entries::new(),
    };
    let old = entries(&render(before))?;
    let new = entries(&render(after))?;
    // Selecting Automatic removes an optional override.
    managed.retain(|key, _| !old.contains_key(key) || new.contains_key(key));
    for (key, value) in new {
        if old.get(&key) != Some(&value) {
            managed.insert(key, value);
        }
    }
    Ok(module(managed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DryRun, HyprlandBackend};
    use settings_core::Backend;
    use std::fs;

    #[test]
    fn unrelated_settings_stay_in_the_main_config_across_restarts() {
        let dir = std::env::temp_dir().join(format!("wcg-overrides-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("waylandconfigui.lua");
        let backend = HyprlandBackend::with_runner(DryRun, dir.clone());
        let mut s = backend.read_current().unwrap();
        s.border_size = 3;
        backend.apply(&s).unwrap();
        let first = fs::read_to_string(&path).unwrap();
        assert_eq!(entries(&first).unwrap().len(), 1);
        assert!(first.contains("border_size = 3,"));
        let restarted = HyprlandBackend::with_runner(DryRun, dir.clone());
        restarted.set_baseline(&s);
        s.input.touchpad_natural_scroll = !s.input.touchpad_natural_scroll;
        restarted.apply(&s).unwrap();
        let second = fs::read_to_string(&path).unwrap();
        assert_eq!(entries(&second).unwrap().len(), 2);
        assert!(second.contains("border_size = 3,"));
        assert!(second.contains("touchpad = {"));
        assert_eq!(
            fs::read_to_string(path.with_extension("lua.bak")).unwrap(),
            first
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn full_legacy_module_survives_migration_and_automatic_removes_one_override() {
        let mut s = Settings::default();
        s.input.accel_profile = "flat".into();
        let legacy = render(&s);
        let mut edited = s.clone();
        edited.input.accel_profile.clear();
        edited.animations = !s.animations;
        let new = merge(Some(legacy.as_bytes()), &s, &edited).unwrap();
        assert_eq!(entries(&new).unwrap(), entries(&render(&edited)).unwrap());
        assert_eq!(merge(Some(new.as_bytes()), &edited, &edited).unwrap(), new);
    }

    #[test]
    fn unknown_modules_are_not_replaced() {
        let s = Settings::default();
        assert!(merge(Some(b"require('custom')"), &s, &s).is_err());
    }
}
