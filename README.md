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
cd waylandconfigui
cargo build --release
./target/release/waylandconfigui
```

On Debian/Ubuntu you may need: `sudo apt install libfontconfig1-dev libxkbcommon-dev libwayland-dev`.

### Try the editor without Hyprland

Run `cargo run --locked -- --dry-run`. Apply writes the Lua module and settings snapshot
under `~/.config/waylandconfigui/dry-run/`. Restart with the same flag to reopen the test
profile. The sidebar shows **Dry run**. This mode skips compositor commands.

### One-time setup

Make a change and press **Apply** in a Hyprland session to create
`~/.config/hypr/waylandconfigui.lua`. The app never edits your `hyprland.lua`.
Once the module exists, add this line to the **end** of your `hyprland.lua`:

```lua
require("hypr.waylandconfigui")
```

Remove that line and reload Hyprland to stop loading the module.

## How it works

1. At startup the app reads options with `hyprctl -j --batch`. If it cannot match the replies to the requested keys, it tries individual reads.
2. **Apply** merges changed values with the overrides already in the generated module. Existing modules from older versions keep their previous assignments. Keep handwritten Lua in a separate file.
3. The app backs up the module, requests a reload and checks `hyprctl configerrors`. A new error triggers rollback.
4. After a successful save, `~/.config/waylandconfigui/settings.toml` holds an editor snapshot for offline use.

Changing an unrelated setting leaves custom gradients and asymmetric gaps alone.
Editing the corresponding colour or gap control replaces that entire value with
the solid colour or uniform gap shown in the editor.

### Graphics tablets

Open **Input → Devices**. Enter each coordinate or size as two space-separated
numbers, for example `-1920 0` for the screen offset or `200.5 120` for the active
size in millimetres. Use `0 0` to reset the mapped region size. Turn off either
device pressure default to adjust that threshold. In button event mode, use a
Linux button code such as `331` for `BTN_STYLUS`, or `0` for the hardware default.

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

## License

[GPL-3.0](LICENSE). The UI toolkit [Slint](https://slint.dev) is used under GPLv3.
