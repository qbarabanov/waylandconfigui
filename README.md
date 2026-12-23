# WaylandConfiGui

A small, fast graphical settings app for Wayland compositors, written in Rust.
**Hyprland** first, **niri** next.

> **Status: early development (v0.1).** Appearance, Input and the Community store work with Hyprland.

| Light | Dark |
|---|---|
| ![Light theme](docs/screenshot-light.png) | ![Dark theme](docs/screenshot-dark.png) |

![Community store](docs/screenshot-store.png)

## Features

- Appearance options: gaps (inner, outer, workspace), border size and behaviour, rounding, layout, opacity, dimming, blur (size, passes, X-ray), shadows, animations, VRR/tearing and more
- Input options: keyboard layout and repeat, pointer sensitivity and acceleration, scroll and focus behaviour, touchpad gestures, touchscreen and tablet mapping
- A "?" tip next to every option explains it in plain words
- Full RGB colour editor for active and inactive borders, with presets
- Active / inactive opacity, dimming of inactive windows
- Switches for blur, shadows and animations (turn them off for best performance)
- Live preview that reflects every setting; Hyprland changes only when you press **Apply**
- Automatic backup, and automatic rollback if Hyprland reports a new config error
- Light and dark theme with a smooth transition (one button, top right)
- **Community configs**: browse configs shared by other users as cards, open details, load one into the editor (nothing changes until you press Apply)
- English and Russian interface (three-dots menu, top right)
- Light on resources: software renderer, solid colours only (no blur, no shadows), about 0 % CPU while idle

## Requirements

- Hyprland **0.57 or newer** (Lua configuration)
- Rust (stable) to build from source

## Install

```bash
git clone https://github.com/USERNAME/WaylandConfiGui.git
cd WaylandConfiGui
cargo build --release
./target/release/waylandconfigui
```

On Debian/Ubuntu you may need: `sudo apt install libfontconfig1-dev libxkbcommon-dev libwayland-dev`.

### One-time setup

The app never edits your `hyprland.lua`. It writes its own file,
`~/.config/hypr/waylandconfigui.lua`. Add this line to the **end** of your `hyprland.lua`:

```lua
require("hypr.waylandconfigui")
```

To undo everything, remove that line.

## Trying it without Hyprland

```bash
./target/release/waylandconfigui --dry-run
```

`--dry-run` does not call `hyprctl`; the generated Lua file is written to
`~/.config/waylandconfigui/dry-run/`.

## How it works

1. Current values are read with `hyprctl -j getoption`.
2. Your choices are saved to `~/.config/waylandconfigui/settings.toml`.
3. A Lua file is generated, Hyprland is reloaded (`hyprctl reload`) and `hyprctl configerrors` is checked.
4. If a new error appears, the previous file is restored.

## Project layout

```
crates/core       settings model, Backend trait, storage (no Hyprland, no GUI)
crates/hyprland   Hyprland backend: hyprctl, parsing, Lua generation, safe apply
crates/app        Slint user interface
  ui/theme.slint        colours and shared state
  ui/widgets.slint      reusable controls
  ui/appearance.slint   the Appearance page and the preview
  ui/input.slint        the Input page (keyboard, pointer, touchpad, devices)
  ui/store.slint        the community store overlay (cards and details)
  ui/main.slint         the window
  src/bridge.rs         connects the window to the backend
  src/store.rs          downloads the store index (with bundled fallback)
  lang/ru/              Russian translation (.po)
```

Adding a compositor means adding a new backend crate that implements `Backend`.

## Community store

The store is a plain git repository with an `index.toml`; see [docs/store.md](docs/store.md).
Entries are data only (numbers, colours, switches), never code, so a downloaded config cannot run anything.
Set `WCG_STORE_URL` to use another index.

See [docs/architecture.md](docs/architecture.md) for how the code is organised and how to add a setting or a compositor.

## Roadmap

- [x] Appearance page for Hyprland
- [x] Input settings (keyboard, pointer, touchpad, devices)
- [x] Community store (read-only), English and Russian UI
- [ ] Publishing your own config from the app
- [ ] Keybinding editor with conflict detection
- [ ] niri backend
- [ ] Packages (AUR)

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## License

[GPL-3.0](LICENSE). The UI toolkit [Slint](https://slint.dev) is used under GPLv3.
