//! Detecting which Wayland compositor is running or installed.
//!
//! Detection is deliberately dependency-free: environment variables tell us
//! what is running, and a PATH lookup tells us what is installed. The UI shows
//! both and hides the settings when the running compositor is not the one the
//! active backend talks to.

use std::env;
use std::path::PathBuf;

/// Compositors we recognise, in display order.
pub const KNOWN: &[&str] = &[
    "Hyprland", "niri", "Sway", "River", "Wayfire", "labwc", "Plasma", "GNOME", "COSMIC", "Weston",
];

/// What the current environment tells us about compositors.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Detected {
    /// The compositor this session is running under, if recognised.
    pub running: Option<&'static str>,
    /// Compositors whose executables are present in PATH.
    pub installed: Vec<&'static str>,
}

impl Detected {
    /// Probes the real process environment and PATH.
    pub fn probe() -> Self {
        Self::probe_with(|key| env::var(key).ok(), in_path)
    }

    /// Testable core: `env` and `has_bin` are injected.
    pub fn probe_with(
        env: impl Fn(&str) -> Option<String>,
        has_bin: impl Fn(&str) -> bool,
    ) -> Self {
        let non_empty = |key: &str| env(key).filter(|value| !value.trim().is_empty());

        let running = if non_empty("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
            Some("Hyprland")
        } else if non_empty("NIRI_SOCKET").is_some() {
            Some("niri")
        } else if non_empty("SWAYSOCK").is_some() {
            Some("Sway")
        } else {
            non_empty("XDG_CURRENT_DESKTOP").and_then(|desktop| {
                desktop.split([':', ';', ',']).find_map(|part| {
                    match part.trim().to_ascii_lowercase().as_str() {
                        "hyprland" => Some("Hyprland"),
                        "niri" => Some("niri"),
                        "sway" => Some("Sway"),
                        "river" => Some("River"),
                        "wayfire" => Some("Wayfire"),
                        "labwc" => Some("labwc"),
                        "kde" | "plasma" => Some("Plasma"),
                        "gnome" => Some("GNOME"),
                        "cosmic" => Some("COSMIC"),
                        "weston" => Some("Weston"),
                        _ => None,
                    }
                })
            })
        };

        let installed = KNOWN
            .iter()
            .copied()
            .filter(|name| binaries(name).iter().any(|bin| has_bin(bin)))
            .collect();

        Self { running, installed }
    }

    /// Whether the active backend may configure this session.
    /// With no recognised running compositor we allow a preview / offline setup.
    pub fn supports_target(&self, target: &str) -> bool {
        match self.running {
            Some(running) => running == target,
            None => true,
        }
    }

    /// Installed compositors as a comma-separated line for the UI.
    pub fn installed_list(&self) -> String {
        self.installed.join(", ")
    }
}

/// Executables that mean a compositor is installed.
fn binaries(compositor: &str) -> &'static [&'static str] {
    match compositor {
        "Hyprland" => &["Hyprland", "hyprctl"],
        "niri" => &["niri"],
        "Sway" => &["sway"],
        "River" => &["river"],
        "Wayfire" => &["wayfire"],
        "labwc" => &["labwc"],
        "Plasma" => &["kwin_wayland"],
        "GNOME" => &["gnome-shell"],
        "COSMIC" => &["cosmic-comp"],
        "Weston" => &["weston"],
        _ => &[],
    }
}

/// True when `bin` exists in any directory of PATH.
fn in_path(bin: &str) -> bool {
    let Some(path) = env::var_os("PATH") else {
        return false;
    };
    env::split_paths(&path).any(|dir| {
        let candidate: PathBuf = dir.join(bin);
        candidate.is_file()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect(env: &[(&str, &str)], bins: &[&str]) -> Detected {
        Detected::probe_with(
            |key| {
                env.iter()
                    .find(|(name, _)| *name == key)
                    .map(|(_, value)| (*value).to_owned())
            },
            |bin| bins.contains(&bin),
        )
    }

    #[test]
    fn hyprland_session_is_running() {
        let d = detect(
            &[("HYPRLAND_INSTANCE_SIGNATURE", "_1")],
            &["Hyprland", "hyprctl"],
        );
        assert_eq!(d.running, Some("Hyprland"));
        assert_eq!(d.installed, vec!["Hyprland"]);
        assert!(d.supports_target("Hyprland"));
        assert_eq!(d.installed_list(), "Hyprland");
    }

    #[test]
    fn niri_session_hides_hyprland_settings() {
        let d = detect(
            &[("NIRI_SOCKET", "/run/user/1000/niri.sock")],
            &["niri", "hyprctl"],
        );
        assert_eq!(d.running, Some("niri"));
        assert_eq!(d.installed_list(), "Hyprland, niri");
        assert!(!d.supports_target("Hyprland"));
        assert!(d.supports_target("niri"));
    }

    #[test]
    fn desktop_name_is_a_fallback() {
        let d = detect(
            &[
                ("XDG_CURRENT_DESKTOP", "KDE;Plasma"),
                ("WAYLAND_DISPLAY", "wayland-0"),
            ],
            &["kwin_wayland"],
        );
        assert_eq!(d.running, Some("Plasma"));
        assert_eq!(d.installed, vec!["Plasma"]);
        assert!(!d.supports_target("Hyprland"));

        let sway = detect(&[("XDG_CURRENT_DESKTOP", "sway:wlroots")], &[]);
        assert_eq!(sway.running, Some("Sway"));
    }

    #[test]
    fn specific_variables_win_over_desktop_name() {
        let d = detect(
            &[
                ("HYPRLAND_INSTANCE_SIGNATURE", "_1"),
                ("XDG_CURRENT_DESKTOP", "KDE"),
            ],
            &[],
        );
        assert_eq!(d.running, Some("Hyprland"));
    }

    #[test]
    fn empty_env_allows_preview() {
        let d = detect(&[], &[]);
        assert_eq!(d.running, None);
        assert!(d.installed.is_empty());
        assert_eq!(d.installed_list(), "");
        assert!(d.supports_target("Hyprland"));
    }

    #[test]
    fn blank_variables_are_ignored() {
        let d = detect(&[("HYPRLAND_INSTANCE_SIGNATURE", "  ")], &[]);
        assert_eq!(d.running, None);
    }

    #[test]
    fn all_recognised_compositors_have_binaries() {
        for name in KNOWN {
            assert!(!binaries(name).is_empty(), "no binary rule for {name}");
        }
    }
}
