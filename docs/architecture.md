# Architecture

```
            ┌──────────────────────────── crates/app ────────────────────────────┐
 user  ───► │ ui/*.slint  ◄── AppState ──►  src/bridge.rs  ──►  Backend (trait)   │
            │ (look, state)                 (glue, threads)      │                │
            │                               src/store.rs ──► network (https)     │
            └────────────────────────────────────────────────────┼───────────────┘
                                                                  ▼
 crates/core   Settings, Backend trait, storage, store parser   crates/hyprland
 (no GUI, no compositor)  ◄────────── depends on ──────────────  (hyprctl, Lua, rollback)
```

Rules that keep the project scalable:

1. **Dependencies point one way:** `app → backends → core`. Core never knows about a compositor or a GUI.
2. **`Settings` is the single model.** The UI edits it, the store ships it, backends translate it.
3. **Backends never edit the user's own config.** They write one generated file and verify the result.
4. **Everything external goes through a trait** (`Backend`, `Runner`), so it can be faked in tests and in `--dry-run`.
5. **Slow work never runs on the UI thread** (applying, downloading).
6. **Solid colours only in the UI.** No blur, shadows or gradients: this is a performance feature.

## Checklist: adding a new setting

1. `crates/core/src/settings.rs`: field, limit constant, `clamped()`, default.
2. `crates/hyprland/src/lua.rs`: write it into the generated Lua (update the expected-text test).
3. `crates/hyprland/src/lib.rs`: read it with `hyprctl -j getoption <name>` in `read_current`.
4. `crates/app/ui/theme.slint`: property in `AppState`.
5. `crates/app/src/bridge.rs`: one line in `push` and one in `pull`.
6. `crates/app/ui/appearance.slint` or `crates/app/ui/input.slint`: the matching `SliderRow`/`SwitchRow`/`ChoiceRow`/`TextFieldRow` with a `help:` text.
7. `crates/app/lang/ru/LC_MESSAGES/waylandconfigui.po`: Russian text for every new string.

## Checklist: adding a compositor (for example niri)

1. New crate `crates/niri` implementing `Backend` (it reads and writes niri's KDL file).
2. Detect the compositor in `main.rs` (`XDG_CURRENT_DESKTOP` or the compositor's own variable).
3. Hide controls the backend does not support, using `Backend::supports`.
