//! WaylandConfiGui: graphical settings for Wayland compositors.
//!
//! Start-up order (it matters):
//! 1. pick the backend (real Hyprland or `--dry-run`);
//! 2. read current settings from the compositor, falling back to our saved file;
//! 3. create the window, **then** select the language (Slint requires that order);
//! 4. fill the window with the settings and wire the buttons (`bridge`);
//! 5. run the event loop.
//!
//! Module map: `bridge` = window <-> backend glue, `store` = community store client.

mod bridge;
mod store;
mod wm;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use hyprland_backend::{DryRun, HyprlandBackend};
use settings_core::{config_dir, load_prefs, load_settings, Backend};
use slint::ComponentHandle;

// Generated from `ui/main.slint` by build.rs: `MainWindow`, `AppState`, `Palette`, `Look`, `StoreCard`.
slint::include_modules!();

/// Text for `--help`.
const HELP: &str = "\
WaylandConfiGui 0.1

USAGE:
    waylandconfigui [--dry-run]

OPTIONS:
    --dry-run   Do not talk to Hyprland; write the Lua file to
                ~/.config/waylandconfigui/dry-run/ instead. For testing.
    -h, --help  Show this help.
";

/// `~/.config/waylandconfigui`: the app's own files (settings, prefs, dry-run output).
fn app_dir() -> PathBuf {
    config_dir().join("waylandconfigui")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        print!("{HELP}");
        return Ok(());
    }

    let dry_run = args.iter().any(|a| a == "--dry-run");
    // Which compositor the session runs and which are installed; `--dry-run`
    // never touches a compositor, so the settings stay available there.
    let detected = wm::Detected::probe();
    let dry_dir = app_dir().join("dry-run");
    let paths = bridge::Paths {
        settings: if dry_run { dry_dir.clone() } else { app_dir() }.join("settings.toml"),
        prefs: app_dir().join("prefs.toml"),
    };
    let saved = || {
        load_settings(&paths.settings)
            .ok()
            .flatten()
            .unwrap_or_default()
    };

    // The diff must start from the exact values shown, including offline restores.
    let backend: Arc<dyn Backend>;
    let mut note = None;
    let initial = if dry_run {
        let dry = HyprlandBackend::with_runner(DryRun, dry_dir);
        let initial = saved();
        dry.set_baseline(&initial);
        backend = Arc::new(dry);
        initial
    } else {
        let live = HyprlandBackend::new();
        let initial = live.read_current().unwrap_or_else(|e| {
            note = Some(format!("Could not read the current settings: {e}"));
            let fallback = saved();
            live.set_baseline(&fallback);
            fallback
        });
        backend = Arc::new(live);
        initial
    };
    let wm_supported = dry_run || detected.supports_target(backend.name());
    let applied = Arc::new(Mutex::new(initial.clone()));

    let prefs = load_prefs(&paths.prefs);
    let ui = MainWindow::new()?;
    // Must come after the first window is created.
    bridge::set_language(&prefs.lang);
    bridge::set_theme(&ui, prefs.dark);
    let prefs = Arc::new(Mutex::new(prefs));
    bridge::push(&ui, &initial);
    {
        let st = ui.global::<AppState>();
        st.set_dry_run(dry_run);
        st.set_version(env!("CARGO_PKG_VERSION").into());
        st.set_language(
            prefs
                .lock()
                .map(|p| if p.lang == "ru" { "ru" } else { "en" })
                .unwrap_or("en")
                .into(),
        );
        st.set_compositor(backend.name().into());
        st.set_connect_hint(backend.connect_hint().into());
        st.set_connected(backend.is_connected());
        st.set_running_wm(detected.running.unwrap_or("").into());
        st.set_installed_wms(detected.installed_list().into());
        st.set_wm_supported(wm_supported);
        if let Some(note) = note {
            st.set_status(note.into());
            st.set_status_error(true);
        }
    }
    bridge::wire(&ui, &backend, &applied, &prefs, &paths);

    ui.run()?;
    Ok(())
}
