use serde::{Deserialize, Serialize};

/// An sRGB colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// `rrggbb`, lower case, no prefix.
    pub fn to_hex(self) -> String {
        format!("{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// Accepts `rrggbb` or `#rrggbb`.
    pub fn from_hex(text: &str) -> Option<Self> {
        let t = text.trim().trim_start_matches('#');
        if t.len() != 6 || !t.is_ascii() {
            return None;
        }
        let v = u32::from_str_radix(t, 16).ok()?;
        Some(Self::new((v >> 16) as u8, (v >> 8) as u8, v as u8))
    }
}

/// How new windows are arranged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    #[default]
    Dwindle,
    Master,
}

impl Layout {
    pub fn as_str(self) -> &'static str {
        match self {
            Layout::Dwindle => "dwindle",
            Layout::Master => "master",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "dwindle" => Some(Layout::Dwindle),
            "master" => Some(Layout::Master),
            _ => None,
        }
    }
}

/// Window appearance settings shared by every compositor backend.
///
/// This is the single source of truth: the UI edits it, the store ships it,
/// and every backend turns it into its own config format.
/// Opacity and dimming are whole percents (0-100).
///
/// `#[serde(default)]` makes older `settings.toml` files and partial store
/// entries load fine: any missing field falls back to [`Settings::default`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub gaps_in: u32,
    pub gaps_out: u32,
    pub border_size: u32,
    pub rounding: u32,
    pub active_border: Rgb,
    pub inactive_border: Rgb,
    pub active_opacity: u32,
    pub inactive_opacity: u32,
    pub dim_inactive: bool,
    pub dim_strength: u32,
    pub blur: bool,
    pub shadow: bool,
    pub animations: bool,
    pub resize_on_border: bool,
    pub layout: Layout,

    // --- general (extra) ---
    /// Extra gap between workspaces, added to the outer gaps.
    pub gaps_workspaces: u32,
    /// Pixels outside the border that still grab the mouse (needs `resize_on_border`).
    pub extend_border_grab_area: u32,
    /// Show a resize cursor over the border (needs `resize_on_border`).
    pub hover_icon_on_border: bool,
    /// Let games skip vsync (also needs a window rule in the user's config).
    pub allow_tearing: bool,

    // --- decoration (extra) ---
    /// Opacity of fullscreen windows, percent.
    pub fullscreen_opacity: u32,
    /// Dimming strength around windows that use the "dim around" rule, percent.
    pub dim_around: u32,
    /// Blur radius.
    pub blur_size: u32,
    /// How many times the blur is repeated.
    pub blur_passes: u32,
    /// Floating windows ignore tiled windows when blurring (cheaper).
    pub blur_xray: bool,
    /// How far the shadow spreads, in pixels.
    pub shadow_range: u32,
    /// Shadow falloff sharpness, 1 (soft) to 4 (sharp).
    pub shadow_power: u32,

    // --- misc ---
    /// Variable frame rate: redraw only when something changes.
    pub vfr: bool,
    /// Hide the Hyprland logo on the empty wallpaper.
    pub disable_hyprland_logo: bool,
    /// Hide the random splash text on the wallpaper.
    pub disable_splash_rendering: bool,
}

impl Settings {
    pub const MAX_GAPS_IN: u32 = 40;
    pub const MAX_GAPS_OUT: u32 = 60;
    pub const MAX_BORDER: u32 = 20;
    pub const MAX_ROUNDING: u32 = 100;
    /// Lower limit that keeps windows from becoming invisible.
    pub const MIN_OPACITY: u32 = 10;
    pub const MAX_GAPS_WORKSPACES: u32 = 100;
    pub const MAX_GRAB_AREA: u32 = 100;
    pub const MAX_BLUR_SIZE: u32 = 100;
    pub const MAX_BLUR_PASSES: u32 = 10;
    pub const MAX_SHADOW_RANGE: u32 = 100;

    /// Returns a copy with every number forced into its allowed range.
    #[must_use]
    pub fn clamped(&self) -> Self {
        Self {
            gaps_in: self.gaps_in.min(Self::MAX_GAPS_IN),
            gaps_out: self.gaps_out.min(Self::MAX_GAPS_OUT),
            border_size: self.border_size.min(Self::MAX_BORDER),
            rounding: self.rounding.min(Self::MAX_ROUNDING),
            active_opacity: self.active_opacity.clamp(Self::MIN_OPACITY, 100),
            inactive_opacity: self.inactive_opacity.clamp(Self::MIN_OPACITY, 100),
            dim_strength: self.dim_strength.min(100),
            gaps_workspaces: self.gaps_workspaces.min(Self::MAX_GAPS_WORKSPACES),
            extend_border_grab_area: self.extend_border_grab_area.min(Self::MAX_GRAB_AREA),
            fullscreen_opacity: self.fullscreen_opacity.clamp(Self::MIN_OPACITY, 100),
            dim_around: self.dim_around.min(100),
            blur_size: self.blur_size.min(Self::MAX_BLUR_SIZE),
            blur_passes: self.blur_passes.min(Self::MAX_BLUR_PASSES),
            shadow_range: self.shadow_range.min(Self::MAX_SHADOW_RANGE),
            shadow_power: self.shadow_power.clamp(1, 4),
            ..self.clone()
        }
    }
}

impl Default for Settings {
    /// Hyprland's own defaults, so a fresh install changes nothing visible.
    fn default() -> Self {
        Self {
            gaps_in: 5,
            gaps_out: 20,
            border_size: 2,
            rounding: 0,
            active_border: Rgb::new(0xff, 0xff, 0xff),
            inactive_border: Rgb::new(0x44, 0x44, 0x44),
            active_opacity: 100,
            inactive_opacity: 100,
            dim_inactive: false,
            dim_strength: 50,
            blur: true,
            shadow: true,
            animations: true,
            resize_on_border: false,
            layout: Layout::Dwindle,
            gaps_workspaces: 0,
            extend_border_grab_area: 15,
            hover_icon_on_border: true,
            allow_tearing: false,
            fullscreen_opacity: 100,
            dim_around: 40,
            blur_size: 8,
            blur_passes: 1,
            blur_xray: false,
            shadow_range: 4,
            shadow_power: 3,
            vfr: true,
            disable_hyprland_logo: false,
            disable_splash_rendering: false,
        }
    }
}

/// Preferences of the application itself (not of the compositor).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub dark: bool,
    /// Interface language code: `en` or `ru`. Empty means English.
    pub lang: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let c = Rgb::new(0x5b, 0x8c, 0xff);
        assert_eq!(c.to_hex(), "5b8cff");
        assert_eq!(Rgb::from_hex("#5B8CFF"), Some(c));
        assert_eq!(Rgb::from_hex("5b8cf"), None);
        assert_eq!(Rgb::from_hex("zzzzzz"), None);
    }

    #[test]
    fn clamping_limits_values() {
        let s = Settings {
            gaps_in: 999,
            gaps_out: 999,
            border_size: 999,
            rounding: 999,
            active_opacity: 0,
            inactive_opacity: 500,
            dim_strength: 500,
            blur_size: 0,
            blur_passes: 99,
            shadow_power: 9,
            ..Settings::default()
        };
        let c = s.clamped();
        assert_eq!(c.blur_size, 0);
        assert_eq!(c.blur_passes, Settings::MAX_BLUR_PASSES);
        assert_eq!(c.shadow_power, 4);
        assert_eq!(c.gaps_in, Settings::MAX_GAPS_IN);
        assert_eq!(c.gaps_out, Settings::MAX_GAPS_OUT);
        assert_eq!(c.border_size, Settings::MAX_BORDER);
        assert_eq!(c.rounding, Settings::MAX_ROUNDING);
        assert_eq!(c.active_opacity, Settings::MIN_OPACITY);
        assert_eq!(c.inactive_opacity, 100);
        assert_eq!(c.dim_strength, 100);
    }

    #[test]
    fn limits_cover_hyprland_057_ranges() {
        assert_eq!(Settings::MAX_BORDER, 20);
        assert_eq!(Settings::MAX_ROUNDING, 100);
        assert_eq!(Settings::MAX_GAPS_WORKSPACES, 100);
        assert_eq!(Settings::MAX_GRAB_AREA, 100);
        assert_eq!(Settings::MAX_BLUR_SIZE, 100);
        assert_eq!(Settings::MAX_BLUR_PASSES, 10);
        assert_eq!(Settings::MAX_SHADOW_RANGE, 100);
    }

    #[test]
    fn layout_text() {
        assert_eq!(Layout::parse(" Master "), Some(Layout::Master));
        assert_eq!(Layout::parse("scrolling"), None);
        assert_eq!(Layout::Dwindle.as_str(), "dwindle");
    }
}
