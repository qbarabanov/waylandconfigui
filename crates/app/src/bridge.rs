//! Glue between the Slint window and the backend:
//! copying settings in and out, and the button handlers.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use settings_core::{
    save_prefs, save_settings, Backend, InputSettings, Layout, Prefs, Rgb, Settings,
    ACCEL_PROFILES, SCROLL_METHODS, TAP_BUTTON_MAPS,
};
use slint::{ComponentHandle, Model, SharedString};

use crate::{store, AppState, MainWindow, Palette};

/// Copies settings into the window.
pub fn push(ui: &MainWindow, s: &Settings) {
    let st = ui.global::<AppState>();
    st.set_gaps_in(s.gaps_in as f32);
    st.set_gaps_out(s.gaps_out as f32);
    st.set_border_size(s.border_size as f32);
    st.set_rounding(s.rounding as f32);
    st.set_layout_index(s.layout as i32);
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
    st.set_rounding_power((s.rounding_power * 100.0).round());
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

    let input = &s.input;
    st.set_input_kb_model(input.kb_model.as_str().into());
    st.set_input_kb_layout(input.kb_layout.as_str().into());
    st.set_input_kb_variant(input.kb_variant.as_str().into());
    st.set_input_kb_options(input.kb_options.as_str().into());
    st.set_input_kb_rules(input.kb_rules.as_str().into());
    st.set_input_kb_file(input.kb_file.as_str().into());
    st.set_input_numlock_by_default(input.numlock_by_default);
    st.set_input_resolve_binds_by_sym(input.resolve_binds_by_sym);
    st.set_input_repeat_rate(input.repeat_rate as f32);
    st.set_input_repeat_delay(input.repeat_delay as f32);
    st.set_input_sensitivity(input.sensitivity as f32);
    st.set_input_accel_profile(choice_index(&input.accel_profile, ACCEL_PROFILES));
    st.set_input_force_no_accel(input.force_no_accel);
    st.set_input_rotation(input.rotation as f32);
    st.set_input_left_handed(input.left_handed);
    st.set_input_scroll_points(input.scroll_points.as_str().into());
    st.set_input_scroll_method(choice_index(&input.scroll_method, SCROLL_METHODS));
    st.set_input_scroll_button(input.scroll_button as f32);
    st.set_input_scroll_button_lock(input.scroll_button_lock);
    st.set_input_scroll_factor(input.scroll_factor as f32);
    st.set_input_natural_scroll(input.natural_scroll);
    st.set_input_follow_mouse(input.follow_mouse as i32);
    st.set_input_follow_mouse_threshold(input.follow_mouse_threshold as f32);
    st.set_input_swallow_focus_click(input.swallow_focus_click);
    st.set_input_focus_on_close(input.focus_on_close as i32);
    st.set_input_mouse_refocus(input.mouse_refocus);
    st.set_input_float_switch_override_focus(input.float_switch_override_focus as i32);
    st.set_input_special_fallthrough(input.special_fallthrough);
    st.set_input_off_window_axis_events(input.off_window_axis_events as i32);
    st.set_input_emulate_discrete_scroll(input.emulate_discrete_scroll as i32);
    st.set_input_follow_mouse_shrink(input.follow_mouse_shrink as f32);
    st.set_input_touchpad_disable_while_typing(input.touchpad_disable_while_typing);
    st.set_input_touchpad_natural_scroll(input.touchpad_natural_scroll);
    st.set_input_touchpad_scroll_factor(input.touchpad_scroll_factor as f32);
    st.set_input_touchpad_middle_button_emulation(input.touchpad_middle_button_emulation);
    st.set_input_touchpad_tap_button_map(choice_index(
        &input.touchpad_tap_button_map,
        TAP_BUTTON_MAPS,
    ));
    st.set_input_touchpad_clickfinger_behavior(input.touchpad_clickfinger_behavior);
    st.set_input_touchpad_tap_to_click(input.touchpad_tap_to_click);
    st.set_input_touchpad_drag_lock(input.touchpad_drag_lock as i32);
    st.set_input_touchpad_tap_and_drag(input.touchpad_tap_and_drag);
    st.set_input_touchpad_flip_x(input.touchpad_flip_x);
    st.set_input_touchpad_flip_y(input.touchpad_flip_y);
    st.set_input_touchpad_drag_3fg(input.touchpad_drag_3fg as i32);
    st.set_input_touchdevice_transform(input.touchdevice_transform as i32);
    st.set_input_touchdevice_output(input.touchdevice_output.as_str().into());
    st.set_input_touchdevice_enabled(input.touchdevice_enabled);
    st.set_input_virtualkeyboard_share_states(input.virtualkeyboard_share_states as i32);
    st.set_input_virtualkeyboard_release_pressed_on_close(
        input.virtualkeyboard_release_pressed_on_close,
    );
    st.set_input_tablet_enabled(input.tablet_enabled);
    st.set_input_tablet_transform(input.tablet_transform as i32);
    st.set_input_tablet_output(input.tablet_output.as_str().into());
    st.set_input_tablet_left_handed(input.tablet_left_handed);
    st.set_input_tablet_relative_input(input.tablet_relative_input);
    let xy = |[x, y]: [f32; 2]| SharedString::from(format!("{x} {y}"));
    st.set_input_tablet_region_position(xy(input.tablet_region_position));
    st.set_input_tablet_region_size(xy(input.tablet_region_size));
    st.set_input_tablet_active_area_position(xy(input.tablet_active_area_position));
    st.set_input_tablet_active_area_size(xy(input.tablet_active_area_size));
    st.set_input_tablet_absolute_region_position(input.tablet_absolute_region_position);
    st.set_input_tablettool_eraser_button_mode(input.tablettool_eraser_button_mode as i32);
    st.set_input_tablettool_eraser_button_override(input.tablettool_eraser_button_override as i32);
    st.set_input_tablettool_pressure_range_min_auto(input.tablettool_pressure_range_min < 0);
    st.set_input_tablettool_pressure_range_min(if input.tablettool_pressure_range_min < 0 {
        0.0
    } else {
        input.tablettool_pressure_range_min as f32
    });
    st.set_input_tablettool_pressure_range_max_auto(input.tablettool_pressure_range_max < 0);
    st.set_input_tablettool_pressure_range_max(if input.tablettool_pressure_range_max < 0 {
        100.0
    } else {
        input.tablettool_pressure_range_max as f32
    });
}

/// Slider value to a non-negative whole number.
fn whole(v: f32) -> u32 {
    v.round().max(0.0) as u32
}

/// Slider value to a signed whole number (sensitivity can be negative).
fn signed(v: f32) -> i32 {
    v.round() as i32
}

/// Choice or enum index to a non-negative whole number.
fn nonnegative(v: i32) -> u32 {
    v.max(0) as u32
}

/// Slider value to a colour channel 0-255.
fn channel(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

/// Index of a choice string for the UI; unknown values select the first option.
fn choice_index(value: &str, choices: &[&str]) -> i32 {
    choices
        .iter()
        .position(|choice| *choice == value)
        .map_or(0, |i| i as i32)
}

/// Choice string for a UI index; out-of-range indices fall back to automatic.
fn choice_value(index: i32, choices: &[&str]) -> String {
    usize::try_from(index)
        .ok()
        .and_then(|i| choices.get(i))
        .copied()
        .unwrap_or("")
        .to_owned()
}

fn coordinates(text: &str, low: f32, high: f32) -> Option<[f32; 2]> {
    let mut parts = text.split_whitespace();
    let xy = [parts.next()?.parse().ok()?, parts.next()?.parse().ok()?];
    (parts.next().is_none() && xy.iter().all(|v| (low..=high).contains(v))).then_some(xy)
}

/// Reads settings back from the window.
pub fn pull(ui: &MainWindow) -> Result<Settings, SharedString> {
    let st = ui.global::<AppState>();
    if st.get_input_tablettool_eraser_button_mode() == 1
        && !InputSettings::valid_eraser_button(nonnegative(
            st.get_input_tablettool_eraser_button_override(),
        ))
    {
        return Err(st.get_invalid_button());
    }
    let settings = Settings {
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
        rounding_power: st.get_rounding_power() / 100.0,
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
        layout: Layout::BUILT_INS
            .get(st.get_layout_index() as usize)
            .copied()
            .unwrap_or_default(),
        input: InputSettings {
            kb_model: st.get_input_kb_model().to_string(),
            kb_layout: st.get_input_kb_layout().to_string(),
            kb_variant: st.get_input_kb_variant().to_string(),
            kb_options: st.get_input_kb_options().to_string(),
            kb_rules: st.get_input_kb_rules().to_string(),
            kb_file: st.get_input_kb_file().to_string(),
            numlock_by_default: st.get_input_numlock_by_default(),
            resolve_binds_by_sym: st.get_input_resolve_binds_by_sym(),
            repeat_rate: whole(st.get_input_repeat_rate()),
            repeat_delay: whole(st.get_input_repeat_delay()),
            sensitivity: signed(st.get_input_sensitivity()),
            accel_profile: choice_value(st.get_input_accel_profile(), ACCEL_PROFILES),
            force_no_accel: st.get_input_force_no_accel(),
            rotation: whole(st.get_input_rotation()),
            left_handed: st.get_input_left_handed(),
            scroll_points: st.get_input_scroll_points().to_string(),
            scroll_method: choice_value(st.get_input_scroll_method(), SCROLL_METHODS),
            scroll_button: whole(st.get_input_scroll_button()),
            scroll_button_lock: st.get_input_scroll_button_lock(),
            scroll_factor: whole(st.get_input_scroll_factor()),
            natural_scroll: st.get_input_natural_scroll(),
            follow_mouse: nonnegative(st.get_input_follow_mouse()),
            follow_mouse_threshold: whole(st.get_input_follow_mouse_threshold()),
            swallow_focus_click: st.get_input_swallow_focus_click(),
            focus_on_close: nonnegative(st.get_input_focus_on_close()),
            mouse_refocus: st.get_input_mouse_refocus(),
            float_switch_override_focus: nonnegative(st.get_input_float_switch_override_focus()),
            special_fallthrough: st.get_input_special_fallthrough(),
            off_window_axis_events: nonnegative(st.get_input_off_window_axis_events()),
            emulate_discrete_scroll: nonnegative(st.get_input_emulate_discrete_scroll()),
            follow_mouse_shrink: whole(st.get_input_follow_mouse_shrink()),
            touchpad_disable_while_typing: st.get_input_touchpad_disable_while_typing(),
            touchpad_natural_scroll: st.get_input_touchpad_natural_scroll(),
            touchpad_scroll_factor: whole(st.get_input_touchpad_scroll_factor()),
            touchpad_middle_button_emulation: st.get_input_touchpad_middle_button_emulation(),
            touchpad_tap_button_map: choice_value(
                st.get_input_touchpad_tap_button_map(),
                TAP_BUTTON_MAPS,
            ),
            touchpad_clickfinger_behavior: st.get_input_touchpad_clickfinger_behavior(),
            touchpad_tap_to_click: st.get_input_touchpad_tap_to_click(),
            touchpad_drag_lock: nonnegative(st.get_input_touchpad_drag_lock()),
            touchpad_tap_and_drag: st.get_input_touchpad_tap_and_drag(),
            touchpad_flip_x: st.get_input_touchpad_flip_x(),
            touchpad_flip_y: st.get_input_touchpad_flip_y(),
            touchpad_drag_3fg: nonnegative(st.get_input_touchpad_drag_3fg()),
            touchdevice_transform: nonnegative(st.get_input_touchdevice_transform()),
            touchdevice_output: st.get_input_touchdevice_output().to_string(),
            touchdevice_enabled: st.get_input_touchdevice_enabled(),
            virtualkeyboard_share_states: nonnegative(st.get_input_virtualkeyboard_share_states()),
            virtualkeyboard_release_pressed_on_close: st
                .get_input_virtualkeyboard_release_pressed_on_close(),
            tablet_enabled: st.get_input_tablet_enabled(),
            tablet_transform: nonnegative(st.get_input_tablet_transform()),
            tablet_output: st.get_input_tablet_output().to_string(),
            tablet_left_handed: st.get_input_tablet_left_handed(),
            tablet_relative_input: st.get_input_tablet_relative_input(),
            tablet_region_position: coordinates(
                &st.get_input_tablet_region_position(),
                -20000.0,
                20000.0,
            )
            .ok_or_else(|| st.get_invalid_pair())?,
            tablet_region_size: coordinates(&st.get_input_tablet_region_size(), -100.0, 4000.0)
                .ok_or_else(|| st.get_invalid_pair())?,
            tablet_active_area_position: coordinates(
                &st.get_input_tablet_active_area_position(),
                0.0,
                500.0,
            )
            .ok_or_else(|| st.get_invalid_pair())?,
            tablet_active_area_size: coordinates(
                &st.get_input_tablet_active_area_size(),
                0.0,
                500.0,
            )
            .ok_or_else(|| st.get_invalid_pair())?,
            tablet_absolute_region_position: st.get_input_tablet_absolute_region_position(),
            tablettool_eraser_button_mode: nonnegative(
                st.get_input_tablettool_eraser_button_mode(),
            ),
            tablettool_eraser_button_override: nonnegative(
                st.get_input_tablettool_eraser_button_override(),
            ),
            tablettool_pressure_range_min: if st.get_input_tablettool_pressure_range_min_auto() {
                -100
            } else {
                whole(st.get_input_tablettool_pressure_range_min()) as i32
            },
            tablettool_pressure_range_max: if st.get_input_tablettool_pressure_range_max_auto() {
                -100
            } else {
                whole(st.get_input_tablettool_pressure_range_max()) as i32
            },
        },
    }
    .clamped();
    Ok(settings)
}

/// Where the app keeps its own files.
pub struct Paths {
    pub settings: PathBuf,
    pub prefs: PathBuf,
}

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
            let wanted = match pull(&ui) {
                Ok(settings) => settings,
                Err(message) => {
                    st.set_status_error(true);
                    st.set_status(message);
                    return;
                }
            };
            let pressure_ok = {
                let previous = applied.lock().unwrap_or_else(|e| e.into_inner());
                wanted.input.valid_pressure_change(&previous.input)
            };
            if !pressure_ok {
                st.set_status_error(true);
                st.set_status(st.get_invalid_pressure());
                return;
            }
            st.set_busy(true);
            st.set_status_error(false);
            st.set_status(st.get_saving_label());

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
                            // Sliders remain editable while the worker is saving.
                            st.set_dirty(pull(&ui).as_ref() != Ok(&wanted));
                            if let Ok(mut g) = applied.lock() {
                                *g = wanted;
                            }
                            st.set_status_error(false);
                            st.set_status(st.get_saved_label());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordinates_require_two_finite_numbers_in_range() {
        assert_eq!(coordinates("-24  3.5", -100.0, 100.0), Some([-24.0, 3.5]));
        for bad in ["x y", "1", "1 2 3", "NaN 1", "1 inf", "-101 0"] {
            assert!(coordinates(bad, -100.0, 100.0).is_none());
        }
    }

    #[test]
    fn choice_indices_match_hyprland_strings() {
        assert_eq!(choice_index("", ACCEL_PROFILES), 0);
        assert_eq!(choice_index("flat", ACCEL_PROFILES), 2);
        assert_eq!(choice_index("custom", ACCEL_PROFILES), 3);
        assert_eq!(choice_index("unknown", ACCEL_PROFILES), 0);
        assert_eq!(choice_index("no_scroll", SCROLL_METHODS), 4);
        assert_eq!(choice_index("on_button_down", SCROLL_METHODS), 3);
        assert_eq!(choice_index("lmr", TAP_BUTTON_MAPS), 2);
        assert_eq!(choice_index("lrm", TAP_BUTTON_MAPS), 1);

        assert_eq!(choice_value(0, ACCEL_PROFILES), "");
        assert_eq!(choice_value(1, ACCEL_PROFILES), "adaptive");
        assert_eq!(choice_value(2, SCROLL_METHODS), "edge");
        assert_eq!(choice_value(2, TAP_BUTTON_MAPS), "lmr");
        // Out-of-range indices fall back to automatic instead of panicking.
        assert_eq!(choice_value(-1, SCROLL_METHODS), "");
        assert_eq!(choice_value(99, TAP_BUTTON_MAPS), "");
    }

    #[test]
    fn choices_round_trip_every_option() {
        for options in [ACCEL_PROFILES, SCROLL_METHODS, TAP_BUTTON_MAPS] {
            for (i, option) in options.iter().enumerate() {
                let value = choice_value(i as i32, options);
                assert_eq!(value, *option);
                assert_eq!(choice_index(&value, options), i as i32);
            }
        }
    }

    #[test]
    fn signed_values_keep_sensitivity_negative() {
        assert_eq!(signed(-35.0), -35);
        assert_eq!(signed(-0.6), -1);
        assert_eq!(signed(0.0), 0);
        assert_eq!(signed(42.4), 42);
    }

    #[test]
    fn choice_values_never_go_negative() {
        assert_eq!(nonnegative(-3), 0);
        assert_eq!(nonnegative(0), 0);
        assert_eq!(nonnegative(3), 3);
    }
}
