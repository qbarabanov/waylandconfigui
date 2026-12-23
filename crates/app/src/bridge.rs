//! Glue between the Slint window and the backend:
//! copying settings in and out, and the button handlers.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use settings_core::{save_prefs, save_settings, Backend, Layout, Prefs, Rgb, Settings};
use slint::{ComponentHandle, Model, SharedString};

use crate::{store, AppState, MainWindow, Palette};

/// Copies settings into the window.
pub fn push(ui: &MainWindow, s: &Settings) {
    let st = ui.global::<AppState>();
    st.set_gaps_in(s.gaps_in as f32);
    st.set_gaps_out(s.gaps_out as f32);
    st.set_border_size(s.border_size as f32);
    st.set_rounding(s.rounding as f32);
    st.set_layout_master(s.layout == Layout::Master);
    st.set_resize_on_border(s.resize_on_border);
    st.set_active_r(f32::from(s.active_border.r));
    st.set_active_g(f32::from(s.active_border.g));
    st.set_active_b(f32::from(s.active_border.b));
    st.set_inactive_r(f32::from(s.inactive_border.r));
    st.set_inactive_g(f32::from(s.inactive_border.g));
    st.set_inactive_b(f32::from(s.inactive_border.b));
    st.set_shadow_r(f32::from(s.shadow_color.r));
    st.set_shadow_g(f32::from(s.shadow_color.g));
    st.set_shadow_b(f32::from(s.shadow_color.b));
    st.set_glow_r(f32::from(s.glow_color.r));
    st.set_glow_g(f32::from(s.glow_color.g));
    st.set_glow_b(f32::from(s.glow_color.b));
    st.set_active_opacity(s.active_opacity as f32);
    st.set_inactive_opacity(s.inactive_opacity as f32);
    st.set_dim_inactive(s.dim_inactive);
    st.set_dim_strength(s.dim_strength as f32);
    st.set_blur(s.blur);
    st.set_blur_vibrancy(s.blur_vibrancy as f32);
    st.set_blur_popups(s.blur_popups);
    st.set_blur_special(s.blur_special);
    st.set_blur_ignore_opacity(s.blur_ignore_opacity);
    st.set_blur_new_optimizations(s.blur_new_optimizations);
    st.set_shadow(s.shadow);
    st.set_shadow_sharp(s.shadow_sharp);
    st.set_shadow_scale(s.shadow_scale as f32);
    st.set_glow(s.glow);
    st.set_glow_range(s.glow_range as f32);
    st.set_glow_power(s.glow_power as f32);
    st.set_animations(s.animations);
    st.set_motion_blur(s.motion_blur);
    st.set_motion_blur_samples(s.motion_blur_samples as f32);
    st.set_workspace_wraparound(s.workspace_wraparound);
    st.set_gaps_workspaces(s.gaps_workspaces as f32);
    st.set_float_gaps(s.float_gaps as f32);
    st.set_grab_area(s.extend_border_grab_area as f32);
    st.set_hover_icon(s.hover_icon_on_border);
    st.set_allow_tearing(s.allow_tearing);
    st.set_rounding_power(s.rounding_power as f32);
    st.set_fullscreen_opacity(s.fullscreen_opacity as f32);
    st.set_dim_around(s.dim_around as f32);
    st.set_dim_modal(s.dim_modal);
    st.set_dim_special(s.dim_special as f32);
    st.set_blur_size(s.blur_size as f32);
    st.set_blur_passes(s.blur_passes as f32);
    st.set_blur_xray(s.blur_xray);
    st.set_shadow_range(s.shadow_range as f32);
    st.set_shadow_power(s.shadow_power as f32);
    st.set_vfr(s.vfr);
    st.set_no_logo(s.disable_hyprland_logo);
    st.set_no_splash(s.disable_splash_rendering);
}

/// Slider value to a non-negative whole number.
fn whole(v: f32) -> u32 {
    v.round().max(0.0) as u32
}

/// Slider value to a colour channel 0-255.
fn channel(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

/// Reads settings back from the window.
pub fn pull(ui: &MainWindow) -> Settings {
    let st = ui.global::<AppState>();
    Settings {
        gaps_in: whole(st.get_gaps_in()),
        gaps_out: whole(st.get_gaps_out()),
        border_size: whole(st.get_border_size()),
        rounding: whole(st.get_rounding()),
        active_border: Rgb::new(
            channel(st.get_active_r()),
            channel(st.get_active_g()),
            channel(st.get_active_b()),
        ),
        inactive_border: Rgb::new(
            channel(st.get_inactive_r()),
            channel(st.get_inactive_g()),
            channel(st.get_inactive_b()),
        ),
        shadow_color: Rgb::new(
            channel(st.get_shadow_r()),
            channel(st.get_shadow_g()),
            channel(st.get_shadow_b()),
        ),
        glow_color: Rgb::new(
            channel(st.get_glow_r()),
            channel(st.get_glow_g()),
            channel(st.get_glow_b()),
        ),
        active_opacity: whole(st.get_active_opacity()),
        inactive_opacity: whole(st.get_inactive_opacity()),
        dim_inactive: st.get_dim_inactive(),
        dim_strength: whole(st.get_dim_strength()),
        blur: st.get_blur(),
        blur_vibrancy: whole(st.get_blur_vibrancy()),
        blur_popups: st.get_blur_popups(),
        blur_special: st.get_blur_special(),
        blur_ignore_opacity: st.get_blur_ignore_opacity(),
        blur_new_optimizations: st.get_blur_new_optimizations(),
        shadow: st.get_shadow(),
        shadow_sharp: st.get_shadow_sharp(),
        shadow_scale: whole(st.get_shadow_scale()),
        glow: st.get_glow(),
        glow_range: whole(st.get_glow_range()),
        glow_power: whole(st.get_glow_power()),
        animations: st.get_animations(),
        motion_blur: st.get_motion_blur(),
        motion_blur_samples: whole(st.get_motion_blur_samples()),
        workspace_wraparound: st.get_workspace_wraparound(),
        resize_on_border: st.get_resize_on_border(),
        gaps_workspaces: whole(st.get_gaps_workspaces()),
        float_gaps: whole(st.get_float_gaps()),
        extend_border_grab_area: whole(st.get_grab_area()),
        hover_icon_on_border: st.get_hover_icon(),
        allow_tearing: st.get_allow_tearing(),
        rounding_power: whole(st.get_rounding_power()),
        fullscreen_opacity: whole(st.get_fullscreen_opacity()),
        dim_around: whole(st.get_dim_around()),
        dim_modal: st.get_dim_modal(),
        dim_special: whole(st.get_dim_special()),
        blur_size: whole(st.get_blur_size()),
        blur_passes: whole(st.get_blur_passes()),
        blur_xray: st.get_blur_xray(),
        shadow_range: whole(st.get_shadow_range()),
        shadow_power: whole(st.get_shadow_power()),
        vfr: st.get_vfr(),
        disable_hyprland_logo: st.get_no_logo(),
        disable_splash_rendering: st.get_no_splash(),
        layout: if st.get_layout_master() {
            Layout::Master
        } else {
            Layout::Dwindle
        },
    }
    .clamped()
}

/// Where the app keeps its own files.
pub struct Paths {
    pub settings: PathBuf,
    pub prefs: PathBuf,
}

/// Connects every callback of the window.
/// Connects every callback of the window (Apply, Revert, theme, language, store).
///
/// Slow work (talking to the compositor, downloading) runs on worker threads and
/// reports back with `upgrade_in_event_loop`, so the window never freezes.
pub fn wire(
    ui: &MainWindow,
    backend: &Arc<dyn Backend>,
    applied: &Arc<Mutex<Settings>>,
    prefs: &Arc<Mutex<Prefs>>,
    paths: &Paths,
) {
    let st = ui.global::<AppState>();

    st.on_hex(|r, g, b| format!("#{:02x}{:02x}{:02x}", r as u8, g as u8, b as u8).into());

    st.on_theme_changed({
        let path = paths.prefs.clone();
        let prefs = Arc::clone(prefs);
        move |dark| {
            if let Ok(mut p) = prefs.lock() {
                p.dark = dark;
                if let Err(e) = save_prefs(&path, &p) {
                    eprintln!("could not save preferences: {e}");
                }
            }
        }
    });

    st.on_language_changed({
        let weak = ui.as_weak();
        let path = paths.prefs.clone();
        let prefs = Arc::clone(prefs);
        move |lang| {
            set_language(&lang);
            if let Some(ui) = weak.upgrade() {
                ui.global::<AppState>().set_language(lang.clone());
            }
            if let Ok(mut p) = prefs.lock() {
                p.lang = lang.to_string();
                if let Err(e) = save_prefs(&path, &p) {
                    eprintln!("could not save preferences: {e}");
                }
            }
        }
    });

    st.on_open_url(|url| store::open_url(&url));

    // The community store keeps its entries here so "Load" can use the full data.
    let entries: Arc<Mutex<Vec<settings_core::StoreEntry>>> = Arc::new(Mutex::new(Vec::new()));

    let refresh = {
        let weak = ui.as_weak();
        let entries = Arc::clone(&entries);
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let st = ui.global::<AppState>();
            if st.get_store_busy() {
                return;
            }
            st.set_store_busy(true);
            st.set_store_status("Loading…".into());
            let weak = weak.clone();
            let entries = Arc::clone(&entries);
            std::thread::spawn(move || {
                let loaded = store::load();
                if let Ok(mut g) = entries.lock() {
                    g.clone_from(&loaded.entries);
                }
                let list = loaded.entries;
                let status = loaded.status;
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    let st = ui.global::<AppState>();
                    let cards: Vec<crate::StoreCard> = list.iter().map(store::card).collect();
                    st.set_store_items(slint::ModelRc::new(slint::VecModel::from(cards)));
                    st.set_store_status(status.into());
                    st.set_store_busy(false);
                });
            });
        }
    };

    st.on_open_store({
        let weak = ui.as_weak();
        let refresh = refresh.clone();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let st = ui.global::<AppState>();
            st.set_store_selected(-1);
            st.set_page(1);
            // Download once per session; "Refresh" downloads again.
            if st.get_store_items().row_count() == 0 {
                refresh();
            }
        }
    });
    st.on_store_refresh(refresh);

    st.on_store_load({
        let weak = ui.as_weak();
        let entries = Arc::clone(&entries);
        move |index| {
            let Some(ui) = weak.upgrade() else { return };
            let picked = entries
                .lock()
                .ok()
                .and_then(|g| usize::try_from(index).ok().and_then(|i| g.get(i).cloned()));
            let Some(entry) = picked else { return };
            push(&ui, &entry.settings);
            let st = ui.global::<AppState>();
            st.set_dirty(true);
            // Back to the editor, where the loaded values wait for Apply.
            st.set_page(0);
            st.set_status_error(false);
            st.set_status(format!("Loaded \"{}\". Review it and press Apply.", entry.name).into());
        }
    });

    st.on_revert({
        let weak = ui.as_weak();
        let applied = Arc::clone(applied);
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let previous = applied.lock().map(|g| g.clone()).unwrap_or_default();
            push(&ui, &previous);
            let st = ui.global::<AppState>();
            st.set_dirty(false);
            st.set_status(SharedString::new());
            st.set_status_error(false);
        }
    });

    st.on_apply({
        let weak = ui.as_weak();
        let backend = Arc::clone(backend);
        let applied = Arc::clone(applied);
        let settings_path = paths.settings.clone();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let st = ui.global::<AppState>();
            if st.get_busy() || !st.get_wm_supported() {
                return;
            }
            let wanted = pull(&ui);
            st.set_busy(true);
            st.set_status_error(false);
            st.set_status("Applying…".into());

            // hyprctl and file I/O run off the UI thread, so the window never freezes.
            let weak = weak.clone();
            let backend = Arc::clone(&backend);
            let applied = Arc::clone(&applied);
            let settings_path = settings_path.clone();
            std::thread::spawn(move || {
                let result = backend
                    .apply(&wanted)
                    .and_then(|()| save_settings(&settings_path, &wanted));
                let connected = backend.is_connected();
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    let st = ui.global::<AppState>();
                    st.set_busy(false);
                    st.set_connected(connected);
                    match result {
                        Ok(()) => {
                            if let Ok(mut g) = applied.lock() {
                                *g = wanted;
                            }
                            st.set_dirty(false);
                            st.set_status_error(false);
                            st.set_status("Applied".into());
                        }
                        Err(e) => {
                            st.set_status_error(true);
                            st.set_status(e.to_string().into());
                        }
                    }
                });
            });
        }
    });
}

/// Switches the interface language (`en` or `ru`).
pub fn set_language(lang: &str) {
    if let Err(e) = slint::select_bundled_translation(if lang == "ru" { "ru" } else { "en" }) {
        eprintln!("could not select language: {e}");
    }
}

/// Applies the saved theme before the window is shown.
pub fn set_theme(ui: &MainWindow, dark: bool) {
    let palette = ui.global::<Palette>();
    palette.set_dark(dark);
    // Start fully in the saved theme, without a fade from light on launch.
    palette.set_t(if dark { 1.0 } else { 0.0 });
}
