//! Community config store: the data model and a strict parser.
//!
//! Store entries are pure data (numbers, colours, booleans). They never contain
//! Lua or any other code, so a downloaded config cannot run anything: the
//! backend generates its own file from the clamped `Settings`.

use serde::Deserialize;

use crate::{Error, Result, Settings};

const MAX_ENTRIES: usize = 200;
const MAX_TAGS: usize = 3;

/// One shared config as shown in the store.
#[derive(Debug, Clone, PartialEq)]
pub struct StoreEntry {
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub tags: Vec<String>,
    pub version: String,
    pub likes: u32,
    /// Minimal Hyprland version the author tested with (free text, may be empty).
    pub hyprland_min: String,
    pub settings: Settings,
}

#[derive(Deserialize)]
struct RawIndex {
    #[serde(default)]
    config: Vec<RawEntry>,
}

#[derive(Deserialize)]
struct RawEntry {
    id: String,
    name: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    version: String,
    #[serde(default)]
    likes: u32,
    #[serde(default)]
    hyprland_min: String,
    settings: Settings,
}

/// Removes control characters and cuts the text to `max` characters.
fn clean(text: &str, max: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(max)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Parses an `index.toml`. Invalid entries are dropped, the rest is sanitised:
/// text is length-limited, settings are clamped, ids are unique.
pub fn parse_index(text: &str) -> Result<Vec<StoreEntry>> {
    let raw: RawIndex =
        toml::from_str(text).map_err(|e| Error::Parse(format!("store index: {e}")))?;
    let mut out: Vec<StoreEntry> = Vec::new();
    for e in raw.config.into_iter().take(MAX_ENTRIES) {
        let id = clean(&e.id, 48);
        let name = clean(&e.name, 40);
        if id.is_empty() || name.is_empty() || out.iter().any(|x| x.id == id) {
            continue;
        }
        let author = clean(&e.author, 32);
        out.push(StoreEntry {
            id,
            name,
            author: if author.is_empty() {
                "unknown".into()
            } else {
                author
            },
            description: clean(&e.description, 400),
            tags: e
                .tags
                .iter()
                .map(|t| clean(t, 16))
                .filter(|t| !t.is_empty())
                .take(MAX_TAGS)
                .collect(),
            version: clean(&e.version, 12),
            likes: e.likes,
            hyprland_min: clean(&e.hyprland_min, 12),
            settings: e.settings.clamped(),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r##"
[[config]]
id = "calm"
name = "Calm"
author = "ann"
tags = ["minimal", "dark", "quiet", "extra"]
likes = 3
[config.settings]
gaps_in = 999
gaps_out = 10
border_size = 1
rounding = 8
active_border = { r = 1, g = 2, b = 3 }
inactive_border = { r = 4, g = 5, b = 6 }
active_opacity = 100
inactive_opacity = 90
dim_inactive = false
dim_strength = 50
blur = false
shadow = false
animations = true
resize_on_border = false
layout = "master"

[[config]]
id = "calm"
name = "Duplicate id"
[config.settings]
gaps_in = 1
"##;

    #[test]
    fn parses_clamps_and_drops_duplicates() {
        let list = parse_index(SAMPLE).unwrap();
        assert_eq!(list.len(), 1);
        let e = &list[0];
        assert_eq!(e.settings.gaps_in, Settings::MAX_GAPS_IN);
        assert_eq!(e.tags.len(), 3);
        assert_eq!(e.likes, 3);
    }

    #[test]
    fn garbage_is_an_error_and_control_chars_are_stripped() {
        assert!(parse_index("config = 5").is_err());
        assert_eq!(clean("a\u{1b}[31mb", 10), "a[31mb");
    }
}
