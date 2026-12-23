//! Community store client (the data model and parser live in `settings-core`).
//!
//! Community store: downloads `index.toml` (or falls back to bundled examples)
//! and converts entries for the UI.

use std::io::Read;
use std::time::Duration;

use settings_core::{parse_index, Layout, Settings, StoreEntry};

use crate::{Look, StoreCard};

/// Bundled examples, used when the network is unavailable.
const SAMPLE: &str = include_str!("../assets/store-sample.toml");
/// Default store: a plain git repository (see docs/store.md). Replace USERNAME.
const DEFAULT_URL: &str = "https://raw.githubusercontent.com/USERNAME/wcg-store/main/index.toml";
const MAX_BYTES: u64 = 1024 * 1024;

/// Result of one store load: the entries and a line for the status bar.
pub struct Loaded {
    pub entries: Vec<StoreEntry>,
    pub status: String,
}

/// Store address: `WCG_STORE_URL` if set, otherwise the default index.
fn url() -> String {
    std::env::var("WCG_STORE_URL").unwrap_or_else(|_| DEFAULT_URL.to_string())
}

/// Downloads a text file over https with a timeout and a size cap.
fn download(url: &str) -> Result<String, String> {
    if !url.starts_with("https://") {
        return Err("store URL must use https".into());
    }
    let resp = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(5))
        .build()
        .get(url)
        .call()
        .map_err(|e| e.to_string())?;
    let mut text = String::new();
    resp.into_reader()
        .take(MAX_BYTES)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    Ok(text)
}

/// The offline fallback: the examples compiled into the binary.
fn bundled(reason: &str) -> Loaded {
    Loaded {
        entries: parse_index(SAMPLE).unwrap_or_default(),
        status: format!("Offline ({reason}). Showing bundled examples."),
    }
}

/// Blocking: call it from a worker thread.
pub fn load() -> Loaded {
    let url = url();
    if url.contains("USERNAME") {
        return bundled("store address not set");
    }
    match download(&url).and_then(|t| parse_index(&t).map_err(|e| e.to_string())) {
        Ok(entries) if !entries.is_empty() => {
            let n = entries.len();
            Loaded {
                entries,
                status: format!("{n} configs"),
            }
        }
        Ok(_) => bundled("store is empty"),
        Err(e) => bundled(&e),
    }
}

/// Converts plain settings into the struct the miniature desktop draws.
pub fn look(s: &Settings) -> Look {
    let color = |c: settings_core::Rgb| slint::Color::from_rgb_u8(c.r, c.g, c.b);
    Look {
        gaps_in: s.gaps_in as f32,
        gaps_out: s.gaps_out as f32,
        float_gaps: s.float_gaps as f32,
        border_size: s.border_size as f32,
        rounding: s.rounding as f32,
        rounding_power: s.rounding_power as f32,
        layout_master: s.layout == Layout::Master,
        active_color: color(s.active_border),
        inactive_color: color(s.inactive_border),
        active_opacity: s.active_opacity as f32,
        inactive_opacity: s.inactive_opacity as f32,
        dim_inactive: s.dim_inactive,
        dim_strength: s.dim_strength as f32,
        blur: s.blur,
        blur_vibrancy: s.blur_vibrancy as f32,
        blur_popups: s.blur_popups,
        shadow: s.shadow,
        shadow_range: s.shadow_range as f32,
        shadow_power: s.shadow_power as f32,
        shadow_color: color(s.shadow_color),
        shadow_sharp: s.shadow_sharp,
        shadow_scale: s.shadow_scale as f32,
        glow: s.glow,
        glow_range: s.glow_range as f32,
        glow_power: s.glow_power as f32,
        glow_color: color(s.glow_color),
        motion_blur: s.motion_blur,
        motion_blur_samples: s.motion_blur_samples as f32,
        animations: s.animations,
        resize_on_border: s.resize_on_border,
    }
}

/// Converts a store entry into the UI model (adds the hex strings for the detail view).
pub fn card(e: &StoreEntry) -> StoreCard {
    let tags: Vec<slint::SharedString> = e.tags.iter().map(|t| t.as_str().into()).collect();
    StoreCard {
        id: e.id.as_str().into(),
        name: e.name.as_str().into(),
        author: e.author.as_str().into(),
        description: e.description.as_str().into(),
        tags: slint::ModelRc::new(slint::VecModel::from(tags)),
        version: e.version.as_str().into(),
        hyprland_min: e.hyprland_min.as_str().into(),
        likes: e.likes as i32,
        look: look(&e.settings),
        active_hex: format!("#{}", e.settings.active_border.to_hex()).into(),
        inactive_hex: format!("#{}", e.settings.inactive_border.to_hex()).into(),
    }
}

/// Opens an https link in the default browser.
pub fn open_url(url: &str) {
    if url.starts_with("https://") {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bundled_examples_parse() {
        let l = super::bundled("test");
        assert_eq!(l.entries.len(), 6);
    }
}
