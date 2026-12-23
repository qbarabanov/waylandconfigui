# WaylandConfiGui

A small, fast graphical settings app for Wayland compositors, written in Rust.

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
git clone https://github.com/qbarabanov/waylandconfigui.git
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

## How it works

1. Current values are read with `hyprctl -j getoption`.
2. Your choices are saved to `~/.config/waylandconfigui/settings.toml`.
3. A Lua file is generated, Hyprland is reloaded (`hyprctl reload`) and `hyprctl configerrors` is checked.
4. If a new error appears, the previous file is restored.

## Project layout

```text
crates/
├── core/             compositor-independent settings model, Backend trait, storage
├── backends/
│   └── hyprland/     Hyprland backend: hyprctl, parsing, Lua generation, safe apply
└── app/              Slint user interface
    ├── ui/
    │   ├── theme.slint        colours and shared state
    │   ├── widgets.slint      reusable controls
    │   ├── appearance.slint   the Appearance page and the preview
    │   ├── input.slint        the Input page (keyboard, pointer, touchpad, devices)
    │   ├── store.slint        the community store overlay (cards and details)
    │   └── main.slint         the window
    ├── src/
    │   ├── bridge.rs          connects the window to the backend
    │   └── store.rs           downloads the store index (with bundled fallback)
    └── lang/ru/               Russian translation (.po)
```

Adding a compositor means adding a new backend crate that implements `Backend`.

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## License

[GPL-3.0](LICENSE). The UI toolkit [Slint](https://slint.dev) is used under GPLv3.
