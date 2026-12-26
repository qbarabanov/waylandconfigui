use serde::{Deserialize, Serialize};

use crate::InputSettings;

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
    Scrolling,
    Monocle,
}

impl Layout {
    pub const BUILT_INS: [Self; 4] = [Self::Dwindle, Self::Master, Self::Scrolling, Self::Monocle];

    pub fn as_str(self) -> &'static str {
        match self {
            Layout::Dwindle => "dwindle",
            Layout::Master => "master",
            Layout::Scrolling => "scrolling",
            Layout::Monocle => "monocle",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::BUILT_INS
            .into_iter()
            .find(|layout| layout.as_str().eq_ignore_ascii_case(text.trim()))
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    /// Gap between floating windows and monitor edges, in pixels.
    pub float_gaps: u32,
    /// Pixels outside the border that still grab the mouse (needs `resize_on_border`).
    pub extend_border_grab_area: u32,
    /// Show a resize cursor over the border (needs `resize_on_border`).
    pub hover_icon_on_border: bool,
    /// Let games skip vsync (also needs a window rule in the user's config).
    pub allow_tearing: bool,

    // --- decoration (extra) ---
    /// Corner curve power: 1 is square-ish, 2 is a circle, up to 10.
    pub rounding_power: f32,
    /// Opacity of fullscreen windows, percent.
    pub fullscreen_opacity: u32,
    /// Dimming strength around windows that use the "dim around" rule, percent.
    pub dim_around: u32,
    /// Dim the parents of modal windows.
    pub dim_modal: bool,
    /// Dimming of the rest of the screen while a special workspace is open, percent.
    pub dim_special: u32,
    /// Blur radius.
    pub blur_size: u32,
    /// How many times the blur is repeated.
    pub blur_passes: u32,
    /// Floating windows ignore tiled windows when blurring (cheaper).
    pub blur_xray: bool,
    /// Saturation boost of blurred colours, percent (0-100).
    pub blur_vibrancy: u32,
    /// Blur popups such as context menus.
    pub blur_popups: bool,
    /// Blur behind the special workspace (expensive).
    pub blur_special: bool,
    /// Let the blur layer ignore the opacity of the window.
    pub blur_ignore_opacity: bool,
    /// Extra blur optimisations that reduce GPU load.
    pub blur_new_optimizations: bool,
    /// Shadow tint; alpha 0.93 is used when writing Hyprland's config.
    pub shadow_color: Rgb,
    /// How far the shadow spreads, in pixels.
    pub shadow_range: u32,
    /// Shadow falloff sharpness, 1 (soft) to 4 (sharp).
    pub shadow_power: u32,
    /// Crisp shadow edges instead of a soft falloff.
    pub shadow_sharp: bool,
    /// Shadow size scale, percent (5-200).
    pub shadow_scale: u32,
    /// Draw an inner glow around windows.
    pub glow: bool,
    /// How far the inner glow spreads, in pixels.
    pub glow_range: u32,
    /// Glow falloff sharpness, 1 (soft) to 4 (sharp).
    pub glow_power: u32,
    /// Glow tint; alpha 0.93 is used when writing Hyprland's config.
    pub glow_color: Rgb,
    /// Motion blur while moving or resizing windows.
    pub motion_blur: bool,
    /// Number of motion blur samples, 1-64.
    pub motion_blur_samples: u32,
    /// Animate workspace switching over the first and last workspace.
    pub workspace_wraparound: bool,

    // --- misc ---
    /// Variable frame rate: redraw only when something changes.
    pub vfr: bool,
    /// Hide the Hyprland logo on the empty wallpaper.
    pub disable_hyprland_logo: bool,
    /// Hide the random splash text on the wallpaper.
    pub disable_splash_rendering: bool,

    // --- input (keyboard, mouse, touchpad, devices) ---
    /// Hyprland `input:*` options, grouped separately from window appearance.
    pub input: InputSettings,
}

impl Settings {
    pub const MAX_GAPS_IN: u32 = 40;
    pub const MAX_GAPS_OUT: u32 = 60;
    pub const MAX_BORDER: u32 = 20;
    pub const MAX_ROUNDING: u32 = 100;
    /// Lower limit that keeps windows from becoming invisible.
    pub const MIN_OPACITY: u32 = 10;
    pub const MAX_GAPS_WORKSPACES: u32 = 100;
    pub const MAX_FLOAT_GAPS: u32 = 60;
    pub const MAX_GRAB_AREA: u32 = 100;
    pub const MAX_ROUNDING_POWER: f32 = 10.0;
    pub const MAX_GLOW_RANGE: u32 = 100;
    pub const MAX_DIM_SPECIAL: u32 = 100;
    pub const MAX_BLUR_VIBRANCY: u32 = 100;
    pub const MIN_SHADOW_SCALE: u32 = 5;
    pub const MAX_SHADOW_SCALE: u32 = 200;
    pub const MAX_MOTION_BLUR_SAMPLES: u32 = 64;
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
            float_gaps: self.float_gaps.min(Self::MAX_FLOAT_GAPS),
            extend_border_grab_area: self.extend_border_grab_area.min(Self::MAX_GRAB_AREA),
            rounding_power: if self.rounding_power.is_finite() {
                (self.rounding_power.clamp(1.0, Self::MAX_ROUNDING_POWER) * 100.0).round() / 100.0
            } else {
                2.0
            },
            fullscreen_opacity: self.fullscreen_opacity.clamp(Self::MIN_OPACITY, 100),
            dim_around: self.dim_around.min(100),
            dim_special: self.dim_special.min(Self::MAX_DIM_SPECIAL),
            blur_size: self.blur_size.min(Self::MAX_BLUR_SIZE),
            blur_passes: self.blur_passes.min(Self::MAX_BLUR_PASSES),
            blur_vibrancy: self.blur_vibrancy.min(Self::MAX_BLUR_VIBRANCY),
            shadow_range: self.shadow_range.min(Self::MAX_SHADOW_RANGE),
            shadow_power: self.shadow_power.clamp(1, 4),
            shadow_scale: self
                .shadow_scale
                .clamp(Self::MIN_SHADOW_SCALE, Self::MAX_SHADOW_SCALE),
            glow_range: self.glow_range.min(Self::MAX_GLOW_RANGE),
            glow_power: self.glow_power.clamp(1, 4),
            motion_blur_samples: self
                .motion_blur_samples
                .clamp(1, Self::MAX_MOTION_BLUR_SAMPLES),
            input: self.input.clamped(),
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
            border_size: 1,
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
            float_gaps: 0,
            extend_border_grab_area: 15,
            hover_icon_on_border: true,
            allow_tearing: false,
            rounding_power: 2.0,
            fullscreen_opacity: 100,
            dim_around: 40,
            dim_modal: true,
            dim_special: 20,
            blur_size: 8,
            blur_passes: 1,
            blur_xray: false,
            blur_vibrancy: 17,
            blur_popups: false,
            blur_special: false,
            blur_ignore_opacity: true,
            blur_new_optimizations: true,
            shadow_color: Rgb::new(0x1a, 0x1a, 0x1a),
            shadow_range: 4,
            shadow_power: 3,
            shadow_sharp: false,
            shadow_scale: 100,
            glow: false,
            glow_range: 10,
            glow_power: 3,
            glow_color: Rgb::new(0x33, 0xcc, 0xff),
            motion_blur: false,
            motion_blur_samples: 7,
            workspace_wraparound: false,
            vfr: true,
            disable_hyprland_logo: false,
            disable_splash_rendering: false,
            input: InputSettings::default(),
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
    fn decoration_limits_are_clamped() {
        let s = Settings {
            float_gaps: 999,
            rounding_power: 0.0,
            dim_special: 500,
            blur_vibrancy: 500,
            shadow_scale: 999,
            glow_range: 500,
            glow_power: 9,
            motion_blur_samples: 0,
            ..Settings::default()
        };
        let c = s.clamped();
        assert_eq!(c.float_gaps, Settings::MAX_FLOAT_GAPS);
        assert_eq!(c.rounding_power, 1.0);
        assert_eq!(c.dim_special, 100);
        assert_eq!(c.blur_vibrancy, 100);
        assert_eq!(c.shadow_scale, Settings::MAX_SHADOW_SCALE);
        assert_eq!(c.glow_range, Settings::MAX_GLOW_RANGE);
        assert_eq!(c.glow_power, 4);
        assert_eq!(c.motion_blur_samples, 1);

        let low = Settings {
            shadow_scale: 0,
            rounding_power: 99.0,
            ..Settings::default()
        }
        .clamped();
        assert_eq!(Settings::MIN_SHADOW_SCALE, 5);
        assert_eq!(low.shadow_scale, Settings::MIN_SHADOW_SCALE);
        assert_eq!(low.rounding_power, Settings::MAX_ROUNDING_POWER);
    }

    #[test]
    fn defaults_match_hyprland_057() {
        let d = Settings::default();
        assert_eq!(d.border_size, 1);
        assert_eq!(d.gaps_in, 5);
        assert_eq!(d.gaps_out, 20);
        assert_eq!(d.rounding_power, 2.0);
        assert_eq!(d.shadow_scale, 100);
    }

    #[test]
    fn rounding_power_loads_old_integers_and_fractional_toml() {
        for (text, expected) in [("3", 3.0), ("2.75", 2.75), ("nan", 2.0), ("1.235", 1.24)] {
            let s: Settings = toml::from_str(&format!("rounding_power = {text}")).unwrap();
            assert_eq!(s.clamped().rounding_power, expected);
        }
    }

    #[test]
    fn layout_text() {
        assert_eq!(Layout::parse(" Master "), Some(Layout::Master));
        for layout in Layout::BUILT_INS {
            assert_eq!(Layout::parse(layout.as_str()), Some(layout));
            assert_eq!(Layout::BUILT_INS[layout as usize], layout);
        }
        assert_eq!(Layout::parse("unknown"), None);
        assert_eq!(Layout::Dwindle.as_str(), "dwindle");
    }

    #[test]
    fn older_settings_files_get_default_input() {
        let old = r#"
gaps_in = 9
border_size = 2
"#;
        let s: Settings = toml::from_str(old).expect("old settings must still load");
        assert_eq!(s.gaps_in, 9);
        assert_eq!(s.input, InputSettings::default());
    }
}
