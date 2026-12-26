//! Hyprland backend. Supports Hyprland 0.57+ (Lua configuration).
//!
//! The app never edits the user's `hyprland.lua`. It writes its own file,
//! `~/.config/hypr/waylandconfigui.lua`, which the user loads once with
//! `require("hypr.waylandconfigui")`.

mod apply;
mod ipc;
mod lua;
mod overrides;
mod parse;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use settings_core::{config_dir, Backend, Feature, InputSettings, Layout, Result, Settings};

pub use ipc::{DryRun, Hyprctl, Runner};

pub const REQUIRE_LINE: &str = r#"require("hypr.waylandconfigui")"#;

/// Static option names only. No user input goes into the batch command.
const READ_OPTIONS: &[&str] = &[
    "general:gaps_in",
    "general:gaps_out",
    "general:border_size",
    "decoration:rounding",
    "general:col.active_border",
    "general:col.inactive_border",
    "decoration:active_opacity",
    "decoration:inactive_opacity",
    "decoration:dim_inactive",
    "decoration:dim_strength",
    "decoration:blur:enabled",
    "decoration:shadow:enabled",
    "animations:enabled",
    "general:resize_on_border",
    "general:layout",
    "general:gaps_workspaces",
    "general:float_gaps",
    "general:extend_border_grab_area",
    "general:hover_icon_on_border",
    "general:allow_tearing",
    "decoration:rounding_power",
    "decoration:fullscreen_opacity",
    "decoration:dim_around",
    "decoration:dim_modal",
    "decoration:dim_special",
    "decoration:blur:size",
    "decoration:blur:passes",
    "decoration:blur:xray",
    "decoration:blur:vibrancy",
    "decoration:blur:popups",
    "decoration:blur:special",
    "decoration:blur:ignore_opacity",
    "decoration:blur:new_optimizations",
    "decoration:shadow:color",
    "decoration:shadow:range",
    "decoration:shadow:render_power",
    "decoration:shadow:sharp",
    "decoration:shadow:scale",
    "decoration:glow:enabled",
    "decoration:glow:range",
    "decoration:glow:render_power",
    "decoration:glow:color",
    "decoration:motion_blur:enabled",
    "decoration:motion_blur:samples",
    "animations:workspace_wraparound",
    "debug:vfr",
    "misc:disable_hyprland_logo",
    "misc:disable_splash_rendering",
    "input:kb_model",
    "input:kb_layout",
    "input:kb_variant",
    "input:kb_options",
    "input:kb_rules",
    "input:kb_file",
    "input:numlock_by_default",
    "input:resolve_binds_by_sym",
    "input:repeat_rate",
    "input:repeat_delay",
    "input:sensitivity",
    "input:accel_profile",
    "input:force_no_accel",
    "input:rotation",
    "input:left_handed",
    "input:scroll_points",
    "input:scroll_method",
    "input:scroll_button",
    "input:scroll_button_lock",
    "input:scroll_factor",
    "input:natural_scroll",
    "input:follow_mouse",
    "input:follow_mouse_threshold",
    "input:swallow_focus_click",
    "input:focus_on_close",
    "input:mouse_refocus",
    "input:float_switch_override_focus",
    "input:special_fallthrough",
    "input:off_window_axis_events",
    "input:emulate_discrete_scroll",
    "input:follow_mouse_shrink",
    "input:touchpad:disable_while_typing",
    "input:touchpad:natural_scroll",
    "input:touchpad:scroll_factor",
    "input:touchpad:middle_button_emulation",
    "input:touchpad:tap_button_map",
    "input:touchpad:clickfinger_behavior",
    "input:touchpad:tap-to-click",
    "input:touchpad:drag_lock",
    "input:touchpad:tap-and-drag",
    "input:touchpad:flip_x",
    "input:touchpad:flip_y",
    "input:touchpad:drag_3fg",
    "input:touchdevice:transform",
    "input:touchdevice:output",
    "input:touchdevice:enabled",
    "input:virtualkeyboard:share_states",
    "input:virtualkeyboard:release_pressed_on_close",
    "input:tablet:enabled",
    "input:tablet:transform",
    "input:tablet:output",
    "input:tablet:left_handed",
    "input:tablet:relative_input",
    "input:tablet:region_position",
    "input:tablet:region_size",
    "input:tablet:active_area_position",
    "input:tablet:active_area_size",
    "input:tablet:absolute_region_position",
    "input:tablettool:eraser_button_mode",
    "input:tablettool:eraser_button_override",
    "input:tablettool:pressure_range_min",
    "input:tablettool:pressure_range_max",
];

/// True when this process runs inside a Hyprland session.
pub fn detect() -> bool {
    std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
}

/// The Hyprland implementation of [`Backend`].
///
/// Generic over the command runner so tests and `--dry-run` can swap in a fake.
pub struct HyprlandBackend<R: Runner = Hyprctl> {
    runner: R,
    hypr_dir: PathBuf,
    baseline: Mutex<Settings>,
}

impl HyprlandBackend<Hyprctl> {
    /// Backend that talks to the real `hyprctl`; files go to `~/.config/hypr`.
    pub fn new() -> Self {
        Self {
            runner: Hyprctl,
            baseline: Mutex::default(),
            hypr_dir: config_dir().join("hypr"),
        }
    }
}

impl Default for HyprlandBackend<Hyprctl> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: Runner> HyprlandBackend<R> {
    /// Backend with a custom runner and config directory (tests, dry-run).
    pub fn with_runner(runner: R, hypr_dir: PathBuf) -> Self {
        Self {
            runner,
            hypr_dir,
            baseline: Mutex::default(),
        }
    }

    /// Use a restored editor snapshot when there is no live compositor to read.
    pub fn set_baseline(&self, settings: &Settings) {
        *self.baseline.lock().unwrap_or_else(|e| e.into_inner()) = settings.clone();
    }

    /// Our generated file: `<hypr dir>/waylandconfigui.lua`.
    fn lua_path(&self) -> PathBuf {
        self.hypr_dir.join("waylandconfigui.lua")
    }

    /// Raw JSON of one option from `hyprctl -j getoption`, or `None` if it is unavailable.
    fn option(&self, name: &str) -> Option<String> {
        self.runner.run(&["-j", "getoption", name]).ok()
    }

    /// Hyprland 0.57 joins batch replies with three newlines (ipc/s1/S1.cpp).
    /// Check the echoed option names before associating any values with controls.
    fn batch_options(&self, names: &[&'static str]) -> Option<HashMap<&'static str, String>> {
        let commands = format!("getoption {}", names.join(";getoption "));
        let output = self.runner.run(&["-j", "--batch", &commands]).ok()?;
        let mut parts = output.trim().split("\n\n\n");
        let mut values = HashMap::with_capacity(names.len());
        for &name in names {
            let part = parts.next()?.trim();
            if part == "no such option" {
                continue;
            }
            let json: serde_json::Value = serde_json::from_str(part).ok()?;
            if json.get("option")?.as_str()? != name {
                return None;
            }
            values.insert(name, part.to_string());
        }
        parts.next().is_none().then_some(values)
    }

    fn options(&self, names: &[&'static str]) -> HashMap<&'static str, String> {
        if self.runner.supports_batch() {
            if let Some(replies) = self.batch_options(names) {
                return replies;
            }
        }
        // Compatibility path for other runners or unrecognized batch formats.
        let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
        let next = AtomicUsize::new(0);
        let replies = Mutex::new(HashMap::with_capacity(names.len()));
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(name) = names.get(index) else { break };
                    if let Some(reply) = self.option(name) {
                        replies
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .insert(*name, reply);
                    }
                });
            }
        });
        replies.into_inner().unwrap_or_else(|e| e.into_inner())
    }
}

impl<R: Runner> Backend for HyprlandBackend<R> {
    fn name(&self) -> &'static str {
        "Hyprland"
    }

    fn supports(&self, _feature: Feature) -> bool {
        true
    }

    fn read_current(&self) -> Result<Settings> {
        // Fails (instead of returning defaults) when hyprctl itself is unavailable.
        self.runner.run(&["version"])?;
        let d = Settings::default();
        let replies = self.options(READ_OPTIONS);
        let opt = |name: &str| replies.get(name).map(String::as_str);
        let int =
            |name: &str, fallback: u32| opt(name).and_then(parse::int_option).unwrap_or(fallback);
        let pct = |name: &str, fallback: u32| {
            opt(name)
                .and_then(parse::percent_option)
                .unwrap_or(fallback)
        };
        let flag =
            |name: &str, fallback: bool| opt(name).and_then(parse::bool_option).unwrap_or(fallback);
        let colour =
            |name: &str, fallback| opt(name).and_then(parse::color_option).unwrap_or(fallback);
        let text = |name: &str, fallback: &str| {
            opt(name)
                .and_then(parse::str_option)
                .unwrap_or_else(|| fallback.to_owned())
        };
        let scaled = |name: &str, fallback: u32, scale: f64| {
            opt(name)
                .and_then(parse::float_option)
                .map(|v| (v * scale).round().clamp(0.0, f64::from(u32::MAX)) as u32)
                .unwrap_or(fallback)
        };
        let vec2 = |name, fallback| opt(name).and_then(parse::vec2_option).unwrap_or(fallback);
        let pressure = |name, fallback| {
            opt(name)
                .and_then(parse::float_option)
                .map(|v| {
                    if v < 0.0 {
                        -100
                    } else {
                        (v * 100.0).round() as i32
                    }
                })
                .unwrap_or(fallback)
        };
        let sensitivity = opt("input:sensitivity")
            .and_then(parse::float_option)
            .map(|v| (v * 100.0).round().clamp(-100.0, 100.0) as i32)
            .unwrap_or(d.input.sensitivity);
        let input = &d.input;
        let current = Settings {
            gaps_in: int("general:gaps_in", d.gaps_in),
            gaps_out: int("general:gaps_out", d.gaps_out),
            border_size: int("general:border_size", d.border_size),
            rounding: int("decoration:rounding", d.rounding),
            active_border: colour("general:col.active_border", d.active_border),
            inactive_border: colour("general:col.inactive_border", d.inactive_border),
            active_opacity: pct("decoration:active_opacity", d.active_opacity),
            inactive_opacity: pct("decoration:inactive_opacity", d.inactive_opacity),
            dim_inactive: flag("decoration:dim_inactive", d.dim_inactive),
            dim_strength: pct("decoration:dim_strength", d.dim_strength),
            blur: flag("decoration:blur:enabled", d.blur),
            shadow: flag("decoration:shadow:enabled", d.shadow),
            animations: flag("animations:enabled", d.animations),
            resize_on_border: flag("general:resize_on_border", d.resize_on_border),
            layout: opt("general:layout")
                .and_then(parse::str_option)
                .and_then(|t| Layout::parse(&t))
                .unwrap_or(d.layout),
            gaps_workspaces: int("general:gaps_workspaces", d.gaps_workspaces),
            float_gaps: int("general:float_gaps", d.float_gaps),
            extend_border_grab_area: int(
                "general:extend_border_grab_area",
                d.extend_border_grab_area,
            ),
            hover_icon_on_border: flag("general:hover_icon_on_border", d.hover_icon_on_border),
            allow_tearing: flag("general:allow_tearing", d.allow_tearing),
            rounding_power: opt("decoration:rounding_power")
                .and_then(parse::float_option)
                .map_or(d.rounding_power, |v| v as f32),
            fullscreen_opacity: pct("decoration:fullscreen_opacity", d.fullscreen_opacity),
            dim_around: pct("decoration:dim_around", d.dim_around),
            dim_modal: flag("decoration:dim_modal", d.dim_modal),
            dim_special: pct("decoration:dim_special", d.dim_special),
            blur_size: int("decoration:blur:size", d.blur_size),
            blur_passes: int("decoration:blur:passes", d.blur_passes),
            blur_xray: flag("decoration:blur:xray", d.blur_xray),
            blur_vibrancy: pct("decoration:blur:vibrancy", d.blur_vibrancy),
            blur_popups: flag("decoration:blur:popups", d.blur_popups),
            blur_special: flag("decoration:blur:special", d.blur_special),
            blur_ignore_opacity: flag("decoration:blur:ignore_opacity", d.blur_ignore_opacity),
            blur_new_optimizations: flag(
                "decoration:blur:new_optimizations",
                d.blur_new_optimizations,
            ),
            shadow_color: colour("decoration:shadow:color", d.shadow_color),
            shadow_range: int("decoration:shadow:range", d.shadow_range),
            shadow_power: int("decoration:shadow:render_power", d.shadow_power),
            shadow_sharp: flag("decoration:shadow:sharp", d.shadow_sharp),
            shadow_scale: pct("decoration:shadow:scale", d.shadow_scale),
            glow: flag("decoration:glow:enabled", d.glow),
            glow_range: int("decoration:glow:range", d.glow_range),
            glow_power: int("decoration:glow:render_power", d.glow_power),
            glow_color: colour("decoration:glow:color", d.glow_color),
            motion_blur: flag("decoration:motion_blur:enabled", d.motion_blur),
            motion_blur_samples: int("decoration:motion_blur:samples", d.motion_blur_samples),
            workspace_wraparound: flag("animations:workspace_wraparound", d.workspace_wraparound),
            vfr: flag("debug:vfr", d.vfr),
            disable_hyprland_logo: flag("misc:disable_hyprland_logo", d.disable_hyprland_logo),
            disable_splash_rendering: flag(
                "misc:disable_splash_rendering",
                d.disable_splash_rendering,
            ),
            input: InputSettings {
                kb_model: text("input:kb_model", &input.kb_model),
                kb_layout: text("input:kb_layout", &input.kb_layout),
                kb_variant: text("input:kb_variant", &input.kb_variant),
                kb_options: text("input:kb_options", &input.kb_options),
                kb_rules: text("input:kb_rules", &input.kb_rules),
                kb_file: text("input:kb_file", &input.kb_file),
                numlock_by_default: flag("input:numlock_by_default", input.numlock_by_default),
                resolve_binds_by_sym: flag(
                    "input:resolve_binds_by_sym",
                    input.resolve_binds_by_sym,
                ),
                repeat_rate: int("input:repeat_rate", input.repeat_rate),
                repeat_delay: int("input:repeat_delay", input.repeat_delay),
                sensitivity,
                accel_profile: text("input:accel_profile", &input.accel_profile),
                force_no_accel: flag("input:force_no_accel", input.force_no_accel),
                rotation: int("input:rotation", input.rotation),
                left_handed: flag("input:left_handed", input.left_handed),
                scroll_points: text("input:scroll_points", &input.scroll_points),
                scroll_method: text("input:scroll_method", &input.scroll_method),
                scroll_button: int("input:scroll_button", input.scroll_button),
                scroll_button_lock: flag("input:scroll_button_lock", input.scroll_button_lock),
                scroll_factor: scaled("input:scroll_factor", input.scroll_factor, 100.0),
                natural_scroll: flag("input:natural_scroll", input.natural_scroll),
                follow_mouse: int("input:follow_mouse", input.follow_mouse),
                follow_mouse_threshold: scaled(
                    "input:follow_mouse_threshold",
                    input.follow_mouse_threshold,
                    100.0,
                ),
                swallow_focus_click: flag("input:swallow_focus_click", input.swallow_focus_click),
                focus_on_close: int("input:focus_on_close", input.focus_on_close),
                mouse_refocus: flag("input:mouse_refocus", input.mouse_refocus),
                float_switch_override_focus: int(
                    "input:float_switch_override_focus",
                    input.float_switch_override_focus,
                ),
                special_fallthrough: flag("input:special_fallthrough", input.special_fallthrough),
                off_window_axis_events: int(
                    "input:off_window_axis_events",
                    input.off_window_axis_events,
                ),
                emulate_discrete_scroll: int(
                    "input:emulate_discrete_scroll",
                    input.emulate_discrete_scroll,
                ),
                follow_mouse_shrink: int("input:follow_mouse_shrink", input.follow_mouse_shrink),
                touchpad_disable_while_typing: flag(
                    "input:touchpad:disable_while_typing",
                    input.touchpad_disable_while_typing,
                ),
                touchpad_natural_scroll: flag(
                    "input:touchpad:natural_scroll",
                    input.touchpad_natural_scroll,
                ),
                touchpad_scroll_factor: scaled(
                    "input:touchpad:scroll_factor",
                    input.touchpad_scroll_factor,
                    100.0,
                ),
                touchpad_middle_button_emulation: flag(
                    "input:touchpad:middle_button_emulation",
                    input.touchpad_middle_button_emulation,
                ),
                touchpad_tap_button_map: text(
                    "input:touchpad:tap_button_map",
                    &input.touchpad_tap_button_map,
                ),
                touchpad_clickfinger_behavior: flag(
                    "input:touchpad:clickfinger_behavior",
                    input.touchpad_clickfinger_behavior,
                ),
                touchpad_tap_to_click: flag(
                    "input:touchpad:tap-to-click",
                    input.touchpad_tap_to_click,
                ),
                touchpad_drag_lock: int("input:touchpad:drag_lock", input.touchpad_drag_lock),
                touchpad_tap_and_drag: flag(
                    "input:touchpad:tap-and-drag",
                    input.touchpad_tap_and_drag,
                ),
                touchpad_flip_x: flag("input:touchpad:flip_x", input.touchpad_flip_x),
                touchpad_flip_y: flag("input:touchpad:flip_y", input.touchpad_flip_y),
                touchpad_drag_3fg: int("input:touchpad:drag_3fg", input.touchpad_drag_3fg),
                touchdevice_transform: int(
                    "input:touchdevice:transform",
                    input.touchdevice_transform,
                ),
                touchdevice_output: text("input:touchdevice:output", &input.touchdevice_output),
                touchdevice_enabled: flag("input:touchdevice:enabled", input.touchdevice_enabled),
                virtualkeyboard_share_states: int(
                    "input:virtualkeyboard:share_states",
                    input.virtualkeyboard_share_states,
                ),
                virtualkeyboard_release_pressed_on_close: flag(
                    "input:virtualkeyboard:release_pressed_on_close",
                    input.virtualkeyboard_release_pressed_on_close,
                ),
                tablet_enabled: flag("input:tablet:enabled", input.tablet_enabled),
                tablet_transform: int("input:tablet:transform", input.tablet_transform),
                tablet_output: text("input:tablet:output", &input.tablet_output),
                tablet_left_handed: flag("input:tablet:left_handed", input.tablet_left_handed),
                tablet_relative_input: flag(
                    "input:tablet:relative_input",
                    input.tablet_relative_input,
                ),
                tablet_region_position: vec2(
                    "input:tablet:region_position",
                    input.tablet_region_position,
                ),
                tablet_region_size: vec2("input:tablet:region_size", input.tablet_region_size),
                tablet_active_area_position: vec2(
                    "input:tablet:active_area_position",
                    input.tablet_active_area_position,
                ),
                tablet_active_area_size: vec2(
                    "input:tablet:active_area_size",
                    input.tablet_active_area_size,
                ),
                tablet_absolute_region_position: flag(
                    "input:tablet:absolute_region_position",
                    input.tablet_absolute_region_position,
                ),
                tablettool_eraser_button_mode: int(
                    "input:tablettool:eraser_button_mode",
                    input.tablettool_eraser_button_mode,
                ),
                tablettool_eraser_button_override: int(
                    "input:tablettool:eraser_button_override",
                    input.tablettool_eraser_button_override,
                ),
                tablettool_pressure_range_min: pressure(
                    "input:tablettool:pressure_range_min",
                    input.tablettool_pressure_range_min,
                ),
                tablettool_pressure_range_max: pressure(
                    "input:tablettool:pressure_range_max",
                    input.tablettool_pressure_range_max,
                ),
            },
        }
        .clamped();
        self.set_baseline(&current);
        Ok(current)
    }

    fn apply(&self, settings: &Settings) -> Result<()> {
        let mut baseline = self.baseline.lock().unwrap_or_else(|e| e.into_inner());
        let path = self.lua_path();
        apply::Applier {
            runner: &self.runner,
            lua_path: &path,
        }
        .update(|previous| overrides::merge(previous, &baseline, settings))?;
        *baseline = settings.clamped();
        Ok(())
    }

    fn is_connected(&self) -> bool {
        std::fs::read_to_string(self.hypr_dir.join("hyprland.lua"))
            .map(|t| t.contains("waylandconfigui"))
            .unwrap_or(false)
    }

    fn connect_hint(&self) -> String {
        REQUIRE_LINE.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use settings_core::Rgb;

    /// Mimics `hyprctl -j getoption` replies in Hyprland 0.57.2 shape.
    struct Fake;
    impl Runner for Fake {
        fn run(&self, args: &[&str]) -> Result<String> {
            let reply = match args {
                ["version"] => "Hyprland 0.57.2",
                ["-j", "getoption", name] => match *name {
                    "general:gaps_in" => r#"{"css":"7 7 7 7"}"#,
                    "general:gaps_out" => r#"{"css":"24 24 24 24"}"#,
                    "general:float_gaps" => r#"{"css":"11 11 11 11"}"#,
                    "general:border_size" => r#"{"int":3}"#,
                    "general:col.active_border" => r#"{"gradient":"ee5b8cff 45deg"}"#,
                    "general:col.inactive_border" => r#"{"gradient":"444444 45deg"}"#,
                    "general:layout" => r#"{"str":"master"}"#,
                    "general:resize_on_border" => r#"{"bool":true}"#,
                    "general:hover_icon_on_border" => r#"{"bool":false}"#,
                    "general:allow_tearing" => r#"{"bool":true}"#,
                    "decoration:rounding_power" => r#"{"float":3.25}"#,
                    "decoration:shadow:enabled" => r#"{"bool":false}"#,
                    "decoration:shadow:scale" => r#"{"float":0.75}"#,
                    "decoration:blur:enabled" => r#"{"bool":true}"#,
                    "decoration:blur:size" => r#"{"int":12}"#,
                    "decoration:blur:vibrancy" => r#"{"float":0.30}"#,
                    "decoration:dim_modal" => r#"{"bool":false}"#,
                    "decoration:glow:color" => r#"{"gradient":"eeff0000 0deg"}"#,
                    "decoration:motion_blur:samples" => r#"{"int":12}"#,
                    "animations:enabled" => r#"{"bool":false}"#,
                    "animations:workspace_wraparound" => r#"{"bool":true}"#,
                    "debug:vfr" => r#"{"bool":false}"#,
                    "misc:disable_hyprland_logo" => r#"{"bool":true}"#,
                    _ => "no such option",
                },
                _ => return Err(settings_core::Error::Command("unexpected call".into())),
            };
            Ok(reply.to_owned())
        }
    }

    #[test]
    fn one_batch_reads_all_options_including_missing_ones() {
        struct Batch(AtomicUsize);
        impl Runner for Batch {
            fn supports_batch(&self) -> bool {
                true
            }
            fn run(&self, args: &[&str]) -> Result<String> {
                self.0.fetch_add(1, Ordering::Relaxed);
                match args {
                    ["version"] => Ok("0.57.0".into()),
                    ["-j", "--batch", commands] => {
                        let replies = commands
                            .split(';')
                            .map(|command| match command {
                                "getoption general:border_size" => {
                                    r#"{"option":"general:border_size","int":7}"#
                                }
                                "getoption input:tablet:left_handed" => {
                                    r#"{"option":"input:tablet:left_handed","bool":true}"#
                                }
                                _ => "no such option",
                            })
                            .collect::<Vec<_>>();
                        assert_eq!(replies.len(), READ_OPTIONS.len());
                        Ok(replies.join("\n\n\n"))
                    }
                    _ => panic!("unexpected individual read"),
                }
            }
        }
        let b = HyprlandBackend::with_runner(Batch(AtomicUsize::new(0)), PathBuf::new());
        let settings = b.read_current().unwrap();
        assert_eq!(settings.border_size, 7);
        assert!(settings.input.tablet_left_handed);
        assert_eq!(b.runner.0.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn malformed_batch_falls_back_to_individual_reads() {
        struct Broken;
        impl Runner for Broken {
            fn supports_batch(&self) -> bool {
                true
            }
            fn run(&self, args: &[&str]) -> Result<String> {
                if let ["-j", "--batch", _] = args {
                    return Ok(r#"{"option":"unrelated","int":99}"#.into());
                }
                Fake.run(args)
            }
        }
        let backend = HyprlandBackend::with_runner(Broken, PathBuf::new());
        assert_eq!(backend.read_current().unwrap().border_size, 3);
    }

    #[test]
    fn failed_options_are_not_retried_serially() {
        #[derive(Default)]
        struct Missing(Mutex<Vec<String>>);
        impl Runner for Missing {
            fn run(&self, args: &[&str]) -> Result<String> {
                if let ["-j", "getoption", name] = args {
                    self.0.lock().unwrap().push(name.to_string());
                    return Err(settings_core::Error::Command("unavailable".into()));
                }
                Ok(String::new())
            }
        }
        let backend = HyprlandBackend::with_runner(Missing::default(), PathBuf::new());
        backend.read_current().unwrap();
        let mut calls = backend.runner.0.into_inner().unwrap();
        calls.sort();
        let mut expected = READ_OPTIONS.to_vec();
        expected.sort();
        assert_eq!(calls, expected);
    }

    #[test]
    fn read_current_parses_hyprland_057_replies() {
        let backend = HyprlandBackend::with_runner(Fake, PathBuf::from("unused"));
        let s = backend.read_current().expect("read_current should succeed");
        // CSS gaps, plain ints and floats.
        assert_eq!(s.gaps_in, 7);
        assert_eq!(s.gaps_out, 24);
        assert_eq!(s.float_gaps, 11);
        assert_eq!(s.border_size, 3);
        assert_eq!(s.rounding_power, 3.25);
        assert_eq!(s.blur_size, 12);
        assert_eq!(s.blur_vibrancy, 30);
        assert_eq!(s.shadow_scale, 75);
        assert_eq!(s.motion_blur_samples, 12);
        // Boolean flags.
        assert!(s.resize_on_border);
        assert!(!s.hover_icon_on_border);
        assert!(s.allow_tearing);
        assert!(s.blur);
        assert!(!s.shadow);
        assert!(!s.dim_modal);
        assert!(!s.animations);
        assert!(s.workspace_wraparound);
        assert!(!s.vfr);
        assert!(s.disable_hyprland_logo);
        // Gradients (first colour; alpha may be dropped by Hyprland).
        assert_eq!(s.active_border, Rgb::new(0x5b, 0x8c, 0xff));
        assert_eq!(s.inactive_border, Rgb::new(0x44, 0x44, 0x44));
        assert_eq!(s.glow_color, Rgb::new(0xff, 0x00, 0x00));
        assert_eq!(s.layout, Layout::Master);
    }

    /// Mimics `hyprctl -j getoption` for every input option we manage.
    struct InputFake;
    impl Runner for InputFake {
        fn run(&self, args: &[&str]) -> Result<String> {
            let reply = match args {
                ["version"] => "Hyprland 0.57.2",
                ["-j", "getoption", name] => match *name {
                    "input:kb_model" => r#"{"str":"pc105"}"#,
                    "input:kb_layout" => r#"{"str":"us,ru"}"#,
                    "input:kb_variant" => r#"{"str":"intl"}"#,
                    "input:kb_options" => r#"{"str":"ctrl:nocaps compose:ralt"}"#,
                    "input:kb_rules" => r#"{"str":"evdev"}"#,
                    "input:kb_file" => r#"{"str":"/tmp/keymap.xkb"}"#,
                    "input:numlock_by_default" => r#"{"bool":true}"#,
                    "input:resolve_binds_by_sym" => r#"{"bool":true}"#,
                    "input:repeat_rate" => r#"{"int":45}"#,
                    "input:repeat_delay" => r#"{"int":350}"#,
                    "input:sensitivity" => r#"{"float":-0.35}"#,
                    "input:accel_profile" => r#"{"str":"flat"}"#,
                    "input:force_no_accel" => r#"{"bool":true}"#,
                    "input:rotation" => r#"{"int":90}"#,
                    "input:left_handed" => r#"{"bool":true}"#,
                    "input:scroll_points" => r#"{"str":"0 0 0.5 1 1 2"}"#,
                    "input:scroll_method" => r#"{"str":"edge"}"#,
                    "input:scroll_button" => r#"{"int":9}"#,
                    "input:scroll_button_lock" => r#"{"bool":true}"#,
                    "input:scroll_factor" => r#"{"float":1.75}"#,
                    "input:natural_scroll" => r#"{"bool":true}"#,
                    "input:follow_mouse" => r#"{"int":2}"#,
                    "input:follow_mouse_threshold" => r#"{"float":2.50}"#,
                    "input:swallow_focus_click" => r#"{"bool":true}"#,
                    "input:focus_on_close" => r#"{"int":2}"#,
                    "input:mouse_refocus" => r#"{"bool":false}"#,
                    "input:float_switch_override_focus" => r#"{"int":2}"#,
                    "input:special_fallthrough" => r#"{"bool":true}"#,
                    "input:off_window_axis_events" => r#"{"int":3}"#,
                    "input:emulate_discrete_scroll" => r#"{"int":2}"#,
                    "input:follow_mouse_shrink" => r#"{"int":12}"#,
                    "input:touchpad:disable_while_typing" => r#"{"bool":false}"#,
                    "input:touchpad:natural_scroll" => r#"{"bool":true}"#,
                    "input:touchpad:scroll_factor" => r#"{"float":0.50}"#,
                    "input:touchpad:middle_button_emulation" => r#"{"bool":true}"#,
                    "input:touchpad:tap_button_map" => r#"{"str":"lmr"}"#,
                    "input:touchpad:clickfinger_behavior" => r#"{"bool":true}"#,
                    "input:touchpad:tap-to-click" => r#"{"bool":false}"#,
                    "input:touchpad:drag_lock" => r#"{"int":1}"#,
                    "input:touchpad:tap-and-drag" => r#"{"bool":false}"#,
                    "input:touchpad:flip_x" => r#"{"bool":true}"#,
                    "input:touchpad:flip_y" => r#"{"bool":true}"#,
                    "input:touchpad:drag_3fg" => r#"{"int":2}"#,
                    "input:touchdevice:transform" => r#"{"int":6}"#,
                    "input:touchdevice:output" => r#"{"str":"HDMI-A-1"}"#,
                    "input:touchdevice:enabled" => r#"{"bool":false}"#,
                    "input:virtualkeyboard:share_states" => r#"{"int":1}"#,
                    "input:virtualkeyboard:release_pressed_on_close" => r#"{"bool":true}"#,
                    "input:tablet:region_position" => r#"{"vec2":[-1920,12.5]}"#,
                    "input:tablet:active_area_size" => r#"{"vec2":[250.5,160]}"#,
                    "input:tablettool:pressure_range_min" => r#"{"float":0.12}"#,
                    "input:tablettool:pressure_range_max" => r#"{"float":-1.0}"#,
                    "input:tablettool:eraser_button_override" => r#"{"int":331}"#,
                    "input:tablet:enabled" => r#"{"bool":false}"#,
                    "input:tablet:transform" => r#"{"int":4}"#,
                    "input:tablet:output" => r#"{"str":"DP-2"}"#,
                    "input:tablet:left_handed" => r#"{"bool":true}"#,
                    "input:tablet:relative_input" => r#"{"bool":true}"#,
                    _ => "no such option",
                },
                _ => return Err(settings_core::Error::Command("unexpected call".into())),
            };
            Ok(reply.to_owned())
        }
    }

    #[test]
    fn read_current_parses_hyprland_057_input_options() {
        let backend = HyprlandBackend::with_runner(InputFake, PathBuf::from("unused"));
        let s = backend.read_current().expect("read_current should succeed");
        let i = s.input;
        // Keyboard.
        assert_eq!(i.kb_model, "pc105");
        assert_eq!(i.kb_layout, "us,ru");
        assert_eq!(i.kb_variant, "intl");
        assert_eq!(i.kb_options, "ctrl:nocaps compose:ralt");
        assert_eq!(i.kb_rules, "evdev");
        assert_eq!(i.kb_file, "/tmp/keymap.xkb");
        assert!(i.numlock_by_default);
        assert!(i.resolve_binds_by_sym);
        assert_eq!(i.repeat_rate, 45);
        assert_eq!(i.repeat_delay, 350);
        // Pointer.
        assert_eq!(i.sensitivity, -35);
        assert_eq!(i.accel_profile, "flat");
        assert!(i.force_no_accel);
        assert_eq!(i.rotation, 90);
        assert!(i.left_handed);
        assert_eq!(i.scroll_points, "0 0 0.5 1 1 2");
        assert_eq!(i.scroll_method, "edge");
        assert_eq!(i.scroll_button, 9);
        assert!(i.scroll_button_lock);
        assert_eq!(i.scroll_factor, 175);
        assert!(i.natural_scroll);
        // Focus and window switching.
        assert_eq!(i.follow_mouse, 2);
        assert_eq!(i.follow_mouse_threshold, 250);
        assert!(i.swallow_focus_click);
        assert_eq!(i.focus_on_close, 2);
        assert!(!i.mouse_refocus);
        assert_eq!(i.float_switch_override_focus, 2);
        assert!(i.special_fallthrough);
        assert_eq!(i.off_window_axis_events, 3);
        assert_eq!(i.emulate_discrete_scroll, 2);
        assert_eq!(i.follow_mouse_shrink, 12);
        // Touchpad.
        assert!(!i.touchpad_disable_while_typing);
        assert!(i.touchpad_natural_scroll);
        assert_eq!(i.touchpad_scroll_factor, 50);
        assert!(i.touchpad_middle_button_emulation);
        assert_eq!(i.touchpad_tap_button_map, "lmr");
        assert!(i.touchpad_clickfinger_behavior);
        assert!(!i.touchpad_tap_to_click);
        assert_eq!(i.touchpad_drag_lock, 1);
        assert!(!i.touchpad_tap_and_drag);
        assert!(i.touchpad_flip_x);
        assert!(i.touchpad_flip_y);
        assert_eq!(i.touchpad_drag_3fg, 2);
        // Touchscreen, virtual keyboard and tablet.
        assert_eq!(i.touchdevice_transform, 6);
        assert_eq!(i.touchdevice_output, "HDMI-A-1");
        assert!(!i.touchdevice_enabled);
        assert_eq!(i.virtualkeyboard_share_states, 1);
        assert!(i.virtualkeyboard_release_pressed_on_close);
        assert!(!i.tablet_enabled);
        assert_eq!(i.tablet_transform, 4);
        assert_eq!(i.tablet_output, "DP-2");
        assert!(i.tablet_left_handed);
        assert!(i.tablet_relative_input);
        assert_eq!(i.tablet_region_position, [-1920.0, 12.5]);
        assert_eq!(i.tablet_active_area_size, [250.5, 160.0]);
        assert_eq!(i.tablettool_pressure_range_min, 12);
        assert_eq!(i.tablettool_pressure_range_max, -100);
        assert_eq!(i.tablettool_eraser_button_override, 331);
    }
}
