//! Input settings shared by every compositor backend.
//!
//! The field list mirrors Hyprland 0.57.2 `input:*` options. Tablet geometry uses pairs of finite numbers.
//! Pressure values use hundredths, with -100 selecting the device default.
//! Strings are sanitised and choice fields are restricted to known values in
//! [`InputSettings::clamped`], so generated configs can never contain free-form
//! control characters or invalid choice names.

use serde::{Deserialize, Serialize};

/// Valid values of `input:accel_profile`; the empty string means "automatic".
pub const ACCEL_PROFILES: &[&str] = &["", "adaptive", "flat", "custom"];
/// Valid values of `input:scroll_method`; the empty string means "automatic".
pub const SCROLL_METHODS: &[&str] = &["", "2fg", "edge", "on_button_down", "no_scroll"];
/// Valid values of `input:touchpad:tap_button_map`; empty means "default".
pub const TAP_BUTTON_MAPS: &[&str] = &["", "lrm", "lmr"];

/// Keyboard, mouse, touchpad and device input settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InputSettings {
    // --- keyboard ---
    pub kb_model: String,
    pub kb_layout: String,
    pub kb_variant: String,
    pub kb_options: String,
    pub kb_rules: String,
    pub kb_file: String,
    pub numlock_by_default: bool,
    pub resolve_binds_by_sym: bool,
    /// Key repeat rate in repeats per second (0-200).
    pub repeat_rate: u32,
    /// Delay before a held key repeats, in milliseconds (0-2000).
    pub repeat_delay: u32,

    // --- pointer ---
    /// Mouse sensitivity, hundredths of Hyprland's -1.00..1.00 range.
    pub sensitivity: i32,
    /// Empty, `adaptive`, `flat` or `custom`.
    pub accel_profile: String,
    pub force_no_accel: bool,
    /// Rotation in degrees clockwise (0-359).
    pub rotation: u32,
    pub left_handed: bool,
    /// Custom scroll acceleration curve, used with `accel_profile = "custom"`.
    pub scroll_points: String,
    /// Empty, `2fg`, `edge`, `on_button_down` or `no_scroll`.
    pub scroll_method: String,
    /// Scroll button number; 0 means the default.
    pub scroll_button: u32,
    pub scroll_button_lock: bool,
    /// Scroll multiplier, hundredths (100 = 1.00, max 10000 = 100.00).
    pub scroll_factor: u32,
    pub natural_scroll: bool,

    // --- focus and window switching ---
    /// 0 disabled, 1 follow, 2 detached, 3 separate.
    pub follow_mouse: u32,
    /// Minimum mouse travel before focusing a window, hundredths of a pixel.
    pub follow_mouse_threshold: u32,
    pub swallow_focus_click: bool,
    /// 0 next, 1 cursor, 2 most recently used.
    pub focus_on_close: u32,
    pub mouse_refocus: bool,
    /// 0 off, 1 tiled/floating, 2 also floating-to-floating.
    pub float_switch_override_focus: u32,
    pub special_fallthrough: bool,
    /// 0 ignore, 1 send, 2 clamp, 3 warp.
    pub off_window_axis_events: u32,
    /// 0 disable, 1 non-standard, 2 force all.
    pub emulate_discrete_scroll: u32,
    /// Shrink inactive window hitboxes, in pixels (0-300).
    pub follow_mouse_shrink: u32,

    // --- touchpad ---
    pub touchpad_disable_while_typing: bool,
    pub touchpad_natural_scroll: bool,
    /// Touchpad scroll multiplier, hundredths (100 = 1.00, max 10000 = 100.00).
    pub touchpad_scroll_factor: u32,
    pub touchpad_middle_button_emulation: bool,
    /// Empty, `lrm` or `lmr`.
    pub touchpad_tap_button_map: String,
    pub touchpad_clickfinger_behavior: bool,
    pub touchpad_tap_to_click: bool,
    /// 0 off, 1 on, 2 sticky.
    pub touchpad_drag_lock: u32,
    pub touchpad_tap_and_drag: bool,
    pub touchpad_flip_x: bool,
    pub touchpad_flip_y: bool,
    /// 0 disable, 1 three-finger, 2 four-finger.
    pub touchpad_drag_3fg: u32,

    // --- touchscreen ---
    /// Transform index 0-6.
    pub touchdevice_transform: u32,
    pub touchdevice_output: String,
    pub touchdevice_enabled: bool,

    // --- virtual keyboard ---
    /// 0 disable, 1 enable, 2 only non-IME.
    pub virtualkeyboard_share_states: u32,
    pub virtualkeyboard_release_pressed_on_close: bool,

    // --- graphics tablet ---
    pub tablet_enabled: bool,
    /// Transform index 0-6.
    pub tablet_transform: u32,
    pub tablet_output: String,
    pub tablet_left_handed: bool,
    pub tablet_relative_input: bool,
    pub tablet_region_position: [f32; 2],
    pub tablet_region_size: [f32; 2],
    pub tablet_active_area_position: [f32; 2],
    pub tablet_active_area_size: [f32; 2],
    pub tablet_absolute_region_position: bool,
    pub tablettool_eraser_button_mode: u32,
    pub tablettool_eraser_button_override: u32,
    pub tablettool_pressure_range_min: i32,
    pub tablettool_pressure_range_max: i32,
}

impl InputSettings {
    pub const MAX_REPEAT_RATE: u32 = 200;
    pub const MAX_REPEAT_DELAY: u32 = 2000;
    pub const MIN_SENSITIVITY: i32 = -100;
    pub const MAX_SENSITIVITY: i32 = 100;
    pub const MAX_ROTATION: u32 = 359;
    pub const MAX_SCROLL_BUTTON: u32 = 300;
    /// Hundredths: 10000 = 100.00.
    pub const MAX_SCROLL_FACTOR: u32 = 10000;
    /// Hundredths of a pixel: 10000 = 100.00.
    pub const MAX_FOLLOW_MOUSE_THRESHOLD: u32 = 10000;
    pub const MAX_FOLLOW_MOUSE: u32 = 3;
    pub const MAX_FOCUS_ON_CLOSE: u32 = 2;
    pub const MAX_FLOAT_SWITCH_OVERRIDE_FOCUS: u32 = 2;
    pub const MAX_FOLLOW_MOUSE_SHRINK: u32 = 300;
    pub const MAX_TOUCHPAD_DRAG_LOCK: u32 = 2;
    pub const MAX_TOUCHPAD_DRAG_3FG: u32 = 2;
    pub const MAX_TRANSFORM: u32 = 6;
    pub const MAX_VIRTUALKEYBOARD_SHARE_STATES: u32 = 2;
    /// Longest text kept for free-form input options.
    pub const MAX_TEXT: usize = 128;

    /// Linux input-event-codes.h button groups, excluding KEY_* and tool
    /// proximity/touch events. Zero requests the hardware default.
    pub fn valid_eraser_button(code: u32) -> bool {
        matches!(code, 0 | 0x100..=0x109 | 0x110..=0x117 | 0x120..=0x12b
            | 0x12f..=0x13e | 0x149 | 0x14b..=0x14c | 0x150..=0x151
            | 0x220..=0x223 | 0x2c0..=0x2e7)
    }

    /// Avoid rejecting unrelated edits when a narrow device range rounds
    /// to two equal hundredths in the editor.
    pub fn valid_pressure_change(&self, before: &Self) -> bool {
        let limits = |s: &Self| {
            (
                s.tablettool_pressure_range_min,
                s.tablettool_pressure_range_max,
            )
        };
        let (low, high) = limits(self);
        limits(self) == limits(before) || high < 0 || low < high
    }

    /// Returns a copy with numbers in range, choices valid and text safe.
    #[must_use]
    pub fn clamped(&self) -> Self {
        let pair = |xy: [f32; 2], min, max| {
            xy.map(|v| {
                if v.is_finite() {
                    v.clamp(min, max)
                } else {
                    0.0
                }
            })
        };
        let pressure = |v: i32| if v < 0 { -100 } else { v.min(100) };
        Self {
            kb_model: clean_text(&self.kb_model),
            kb_layout: clean_text(&self.kb_layout),
            kb_variant: clean_text(&self.kb_variant),
            kb_options: clean_text(&self.kb_options),
            kb_rules: clean_text(&self.kb_rules),
            kb_file: clean_text(&self.kb_file),
            repeat_rate: self.repeat_rate.min(Self::MAX_REPEAT_RATE),
            repeat_delay: self.repeat_delay.min(Self::MAX_REPEAT_DELAY),
            sensitivity: self
                .sensitivity
                .clamp(Self::MIN_SENSITIVITY, Self::MAX_SENSITIVITY),
            accel_profile: clean_accel_profile(&self.accel_profile),
            rotation: self.rotation.min(Self::MAX_ROTATION),
            scroll_points: clean_text(&self.scroll_points),
            scroll_method: clean_choice(&self.scroll_method, SCROLL_METHODS),
            scroll_button: self.scroll_button.min(Self::MAX_SCROLL_BUTTON),
            scroll_factor: self.scroll_factor.min(Self::MAX_SCROLL_FACTOR),
            follow_mouse: self.follow_mouse.min(Self::MAX_FOLLOW_MOUSE),
            follow_mouse_threshold: self
                .follow_mouse_threshold
                .min(Self::MAX_FOLLOW_MOUSE_THRESHOLD),
            focus_on_close: self.focus_on_close.min(Self::MAX_FOCUS_ON_CLOSE),
            float_switch_override_focus: self
                .float_switch_override_focus
                .min(Self::MAX_FLOAT_SWITCH_OVERRIDE_FOCUS),
            off_window_axis_events: self.off_window_axis_events.min(3),
            emulate_discrete_scroll: self.emulate_discrete_scroll.min(2),
            follow_mouse_shrink: self.follow_mouse_shrink.min(Self::MAX_FOLLOW_MOUSE_SHRINK),
            touchpad_scroll_factor: self.touchpad_scroll_factor.min(Self::MAX_SCROLL_FACTOR),
            touchpad_tap_button_map: clean_choice(&self.touchpad_tap_button_map, TAP_BUTTON_MAPS),
            touchpad_drag_lock: self.touchpad_drag_lock.min(Self::MAX_TOUCHPAD_DRAG_LOCK),
            touchpad_drag_3fg: self.touchpad_drag_3fg.min(Self::MAX_TOUCHPAD_DRAG_3FG),
            touchdevice_transform: self.touchdevice_transform.min(Self::MAX_TRANSFORM),
            touchdevice_output: clean_text(&self.touchdevice_output),
            virtualkeyboard_share_states: self
                .virtualkeyboard_share_states
                .min(Self::MAX_VIRTUALKEYBOARD_SHARE_STATES),
            tablet_transform: self.tablet_transform.min(Self::MAX_TRANSFORM),
            tablet_output: clean_text(&self.tablet_output),
            tablet_region_position: pair(self.tablet_region_position, -20000.0, 20000.0),
            tablet_region_size: pair(self.tablet_region_size, -100.0, 4000.0),
            tablet_active_area_position: pair(self.tablet_active_area_position, 0.0, 500.0),
            tablet_active_area_size: pair(self.tablet_active_area_size, 0.0, 500.0),
            tablettool_eraser_button_mode: u32::from(self.tablettool_eraser_button_mode == 1),
            tablettool_eraser_button_override: if Self::valid_eraser_button(
                self.tablettool_eraser_button_override,
            ) {
                self.tablettool_eraser_button_override
            } else {
                0
            },
            tablettool_pressure_range_min: pressure(self.tablettool_pressure_range_min),
            tablettool_pressure_range_max: pressure(self.tablettool_pressure_range_max),
            ..self.clone()
        }
    }
}

impl Default for InputSettings {
    /// Hyprland 0.57.2 defaults (see `ConfigValues.cpp`).
    fn default() -> Self {
        Self {
            kb_model: String::new(),
            kb_layout: "us".into(),
            kb_variant: String::new(),
            kb_options: String::new(),
            kb_rules: String::new(),
            kb_file: String::new(),
            numlock_by_default: false,
            resolve_binds_by_sym: false,
            repeat_rate: 25,
            repeat_delay: 600,
            sensitivity: 0,
            accel_profile: String::new(),
            force_no_accel: false,
            rotation: 0,
            left_handed: false,
            scroll_points: String::new(),
            scroll_method: String::new(),
            scroll_button: 0,
            scroll_button_lock: false,
            scroll_factor: 100,
            natural_scroll: false,
            follow_mouse: 1,
            follow_mouse_threshold: 0,
            swallow_focus_click: false,
            focus_on_close: 0,
            mouse_refocus: true,
            float_switch_override_focus: 1,
            special_fallthrough: false,
            off_window_axis_events: 1,
            emulate_discrete_scroll: 1,
            follow_mouse_shrink: 0,
            touchpad_disable_while_typing: true,
            touchpad_natural_scroll: false,
            touchpad_scroll_factor: 100,
            touchpad_middle_button_emulation: false,
            touchpad_tap_button_map: String::new(),
            touchpad_clickfinger_behavior: false,
            touchpad_tap_to_click: true,
            touchpad_drag_lock: 0,
            touchpad_tap_and_drag: true,
            touchpad_flip_x: false,
            touchpad_flip_y: false,
            touchpad_drag_3fg: 0,
            touchdevice_transform: 0,
            touchdevice_output: "[[Auto]]".into(),
            touchdevice_enabled: true,
            virtualkeyboard_share_states: 2,
            virtualkeyboard_release_pressed_on_close: false,
            tablet_enabled: true,
            tablet_transform: 0,
            tablet_output: String::new(),
            tablet_left_handed: false,
            tablet_relative_input: false,
            tablet_region_position: [0.0; 2],
            tablet_region_size: [0.0; 2],
            tablet_active_area_position: [0.0; 2],
            tablet_active_area_size: [0.0; 2],
            tablet_absolute_region_position: false,
            tablettool_eraser_button_mode: 0,
            tablettool_eraser_button_override: 0,
            tablettool_pressure_range_min: -100,
            tablettool_pressure_range_max: -100,
        }
    }
}

/// Strips control characters, keeps the text readable and limits its length.
fn clean_text(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(InputSettings::MAX_TEXT)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Keeps only values from `allowed`; anything else falls back to automatic (`""`).
fn clean_choice(value: &str, allowed: &[&str]) -> String {
    let clean = clean_text(value);
    if allowed.iter().any(|item| *item == clean) {
        clean
    } else {
        String::new()
    }
}

/// Hyprland accepts any value starting with `custom` for `accel_profile`
/// (`strChoice` uses `"custom*"`); normalise that prefix to the plain choice.
fn clean_accel_profile(value: &str) -> String {
    let clean = clean_text(value);
    if clean.starts_with("custom") {
        "custom".to_owned()
    } else {
        clean_choice(&clean, ACCEL_PROFILES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pen_validation_distinguishes_buttons_and_unchanged_pressure() {
        for code in [0, 272, 329, 331, 332] {
            assert!(InputSettings::valid_eraser_button(code));
        }
        for code in [1, 320, 330, 767] {
            assert!(!InputSettings::valid_eraser_button(code));
        }
        let mut input = InputSettings {
            tablettool_pressure_range_min: 12,
            tablettool_pressure_range_max: 12,
            ..Default::default()
        };
        assert!(input.valid_pressure_change(&input));
        assert!(!input.valid_pressure_change(&InputSettings::default()));
        input.tablettool_pressure_range_max = 13;
        assert!(input.valid_pressure_change(&InputSettings::default()));
    }

    #[test]
    fn defaults_match_hyprland_057() {
        let d = InputSettings::default();
        assert_eq!(d.kb_layout, "us");
        assert_eq!(d.repeat_rate, 25);
        assert_eq!(d.repeat_delay, 600);
        assert_eq!(d.scroll_factor, 100);
        assert_eq!(d.follow_mouse, 1);
        assert!(d.mouse_refocus);
        assert_eq!(d.float_switch_override_focus, 1);
        assert_eq!(d.off_window_axis_events, 1);
        assert_eq!(d.emulate_discrete_scroll, 1);
        assert!(d.touchpad_disable_while_typing);
        assert!(d.touchpad_tap_to_click);
        assert!(d.touchpad_tap_and_drag);
        assert_eq!(d.touchpad_scroll_factor, 100);
        assert_eq!(d.touchdevice_output, "[[Auto]]");
        assert!(d.touchdevice_enabled);
        assert_eq!(d.virtualkeyboard_share_states, 2);
        assert!(d.tablet_enabled);
    }

    #[test]
    fn clamping_limits_input_values() {
        let s = InputSettings {
            repeat_rate: 999,
            repeat_delay: 9999,
            sensitivity: -500,
            accel_profile: "bogus".into(),
            rotation: 999,
            scroll_method: "nope".into(),
            scroll_button: 999,
            scroll_factor: 99999,
            follow_mouse: 9,
            follow_mouse_threshold: 99999,
            focus_on_close: 9,
            float_switch_override_focus: 9,
            off_window_axis_events: 9,
            emulate_discrete_scroll: 9,
            follow_mouse_shrink: 999,
            touchpad_scroll_factor: 99999,
            touchpad_tap_button_map: "xyz".into(),
            touchpad_drag_lock: 9,
            touchpad_drag_3fg: 9,
            touchdevice_transform: 99,
            virtualkeyboard_share_states: 99,
            tablet_transform: 99,
            ..InputSettings::default()
        }
        .clamped();
        assert_eq!(s.repeat_rate, InputSettings::MAX_REPEAT_RATE);
        assert_eq!(s.repeat_delay, InputSettings::MAX_REPEAT_DELAY);
        assert_eq!(s.sensitivity, InputSettings::MIN_SENSITIVITY);
        assert_eq!(s.accel_profile, "");
        assert_eq!(s.rotation, InputSettings::MAX_ROTATION);
        assert_eq!(s.scroll_method, "");
        assert_eq!(s.scroll_button, InputSettings::MAX_SCROLL_BUTTON);
        assert_eq!(s.scroll_factor, InputSettings::MAX_SCROLL_FACTOR);
        assert_eq!(s.follow_mouse, InputSettings::MAX_FOLLOW_MOUSE);
        assert_eq!(
            s.follow_mouse_threshold,
            InputSettings::MAX_FOLLOW_MOUSE_THRESHOLD
        );
        assert_eq!(s.focus_on_close, InputSettings::MAX_FOCUS_ON_CLOSE);
        assert_eq!(
            s.float_switch_override_focus,
            InputSettings::MAX_FLOAT_SWITCH_OVERRIDE_FOCUS
        );
        assert_eq!(s.off_window_axis_events, 3);
        assert_eq!(s.emulate_discrete_scroll, 2);
        assert_eq!(
            s.follow_mouse_shrink,
            InputSettings::MAX_FOLLOW_MOUSE_SHRINK
        );
        assert_eq!(s.touchpad_scroll_factor, InputSettings::MAX_SCROLL_FACTOR);
        assert_eq!(s.touchpad_tap_button_map, "");
        assert_eq!(s.touchpad_drag_lock, InputSettings::MAX_TOUCHPAD_DRAG_LOCK);
        assert_eq!(s.touchpad_drag_3fg, InputSettings::MAX_TOUCHPAD_DRAG_3FG);
        assert_eq!(s.touchdevice_transform, InputSettings::MAX_TRANSFORM);
        assert_eq!(
            s.virtualkeyboard_share_states,
            InputSettings::MAX_VIRTUALKEYBOARD_SHARE_STATES
        );
        assert_eq!(s.tablet_transform, InputSettings::MAX_TRANSFORM);

        let high = InputSettings {
            sensitivity: 500,
            accel_profile: "flat".into(),
            scroll_method: "no_scroll".into(),
            touchpad_tap_button_map: "lmr".into(),
            ..InputSettings::default()
        }
        .clamped();
        assert_eq!(high.sensitivity, InputSettings::MAX_SENSITIVITY);
        assert_eq!(high.accel_profile, "flat");
        assert_eq!(high.scroll_method, "no_scroll");
        assert_eq!(high.touchpad_tap_button_map, "lmr");

        // Hyprland's "custom*" prefix stays on the Custom profile instead of
        // being wiped to Automatic.
        let custom = InputSettings {
            accel_profile: "custom 0.0 0.5 1.0".into(),
            ..InputSettings::default()
        }
        .clamped();
        assert_eq!(custom.accel_profile, "custom");
    }

    #[test]
    fn text_is_sanitised_without_losing_spaces() {
        let long = "a".repeat(InputSettings::MAX_TEXT + 20);
        let s = InputSettings {
            kb_layout: " us, ru\n".into(),
            kb_options: "ctrl:nocaps compose:ralt".into(),
            kb_model: "pc105\u{1b}".into(),
            scroll_points: " 0 0 0.5 1 1 2 ".into(),
            tablet_output: long.clone(),
            ..InputSettings::default()
        }
        .clamped();
        assert_eq!(s.kb_layout, "us, ru");
        assert_eq!(s.kb_options, "ctrl:nocaps compose:ralt");
        assert_eq!(s.kb_model, "pc105");
        assert_eq!(s.scroll_points, "0 0 0.5 1 1 2");
        assert_eq!(s.tablet_output.chars().count(), InputSettings::MAX_TEXT);
        assert!(s.tablet_output.chars().all(|c| c == 'a'));
    }
}
