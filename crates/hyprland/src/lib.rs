//! Hyprland backend. Supports Hyprland 0.57+ (Lua configuration).
//!
//! The app never edits the user's `hyprland.lua`. It writes its own file,
//! `~/.config/hypr/waylandconfigui.lua`, which the user loads once with
//! `require("hypr.waylandconfigui")`.

mod apply;
mod ipc;
mod lua;
mod parse;

use std::path::PathBuf;

use settings_core::{config_dir, Backend, Feature, Layout, Result, Settings};

pub use ipc::{DryRun, Hyprctl, Runner};

pub const REQUIRE_LINE: &str = r#"require("hypr.waylandconfigui")"#;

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
}

impl HyprlandBackend<Hyprctl> {
    /// Backend that talks to the real `hyprctl`; files go to `~/.config/hypr`.
    pub fn new() -> Self {
        Self {
            runner: Hyprctl,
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
        Self { runner, hypr_dir }
    }

    /// Our generated file: `<hypr dir>/waylandconfigui.lua`.
    fn lua_path(&self) -> PathBuf {
        self.hypr_dir.join("waylandconfigui.lua")
    }

    /// Raw JSON of one option from `hyprctl -j getoption`, or `None` if it is unavailable.
    fn option(&self, name: &str) -> Option<String> {
        self.runner.run(&["-j", "getoption", name]).ok()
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
        let opt = |name: &str| self.option(name);
        let int = |name: &str, fallback: u32| {
            opt(name)
                .and_then(|j| parse::int_option(&j))
                .unwrap_or(fallback)
        };
        let pct = |name: &str, fallback: u32| {
            opt(name)
                .and_then(|j| parse::percent_option(&j))
                .unwrap_or(fallback)
        };
        let flag = |name: &str, fallback: bool| {
            opt(name)
                .and_then(|j| parse::bool_option(&j))
                .unwrap_or(fallback)
        };
        let colour = |name: &str, fallback| {
            opt(name)
                .and_then(|j| parse::color_option(&j))
                .unwrap_or(fallback)
        };
        Ok(Settings {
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
                .and_then(|j| parse::str_option(&j))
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
            rounding_power: int("decoration:rounding_power", d.rounding_power),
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
            input: d.input,
        }
        .clamped())
    }

    fn apply(&self, settings: &Settings) -> Result<()> {
        let path = self.lua_path();
        apply::Applier {
            runner: &self.runner,
            lua_path: &path,
        }
        .write_and_reload(&lua::render(settings))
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
                    "decoration:rounding_power" => r#"{"float":3.00}"#,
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
    fn read_current_parses_hyprland_057_replies() {
        let backend = HyprlandBackend::with_runner(Fake, PathBuf::from("unused"));
        let s = backend.read_current().expect("read_current should succeed");
        // CSS gaps, plain ints and floats.
        assert_eq!(s.gaps_in, 7);
        assert_eq!(s.gaps_out, 24);
        assert_eq!(s.float_gaps, 11);
        assert_eq!(s.border_size, 3);
        assert_eq!(s.rounding_power, 3);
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
}
