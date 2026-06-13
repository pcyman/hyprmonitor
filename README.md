# hyprmonitor

`hyprmonitor` is an ergonomic monitor profile manager for Hyprland.

It detects monitors through `hyprctl -j monitors all`, helps you arrange them with relative choices like "right of" or "above", saves named profiles, and generates Hyprland 0.55+ Lua monitor config.

## What It Does

- Lists monitors detected by Hyprland.
- Shows available monitor modes and metadata.
- Saves the current monitor layout as a named profile.
- Generates `hl.monitor({ ... })` Lua config for Hyprland 0.55+.
- Applies saved profiles by writing `~/.config/hypr/monitors.lua`.
- Provides a wizard for quickly building monitor layouts.
- Backs up an existing `monitors.lua` to `monitors.lua.bak` before overwriting it.

## Paths

By default, `hyprmonitor` uses:

```text
profiles: ~/.config/hyprmonitor/profiles.toml
monitors: ~/.config/hypr/monitors.lua
```

Check the resolved paths with:

```sh
cargo run -- paths
```

You can override them:

```sh
cargo run -- --profiles-file ./profiles.toml --monitors-file ./monitors.lua paths
```

## Examples

List detected monitors:

```sh
cargo run -- list
```

Show details for one monitor:

```sh
cargo run -- show DP-1
```

Save the current Hyprland monitor setup as a profile:

```sh
cargo run -- save desk
```

List saved profiles:

```sh
cargo run -- profiles
```

Generate Lua config for a profile without applying it:

```sh
cargo run -- generate desk
```

Preview what applying a profile would write:

```sh
cargo run -- apply desk --dry-run
```

Apply a profile to `~/.config/hypr/monitors.lua`:

```sh
cargo run -- apply desk
```

## Wizard

The wizard is the easiest way to build a profile:

```sh
cargo run -- wizard --profile gaming
```

It will ask things like:

```text
Primary monitor: DP-1
Configure DP-3:
Action: place
Place relative to: DP-1
Direction: right
Alignment: top
```

From that, it derives the correct Hyprland position automatically.

You can save and apply in one flow:

```sh
cargo run -- wizard --profile gaming --apply
```

Or preview the generated Lua instead of writing `monitors.lua`:

```sh
cargo run -- wizard --profile gaming --dry-run
```

## Generated Config

Profiles generate Hyprland 0.55+ Lua monitor declarations:

```lua
hl.monitor({ output = "DP-1", mode = "2560x1440@320", position = "0x0", scale = 1 })
hl.monitor({ output = "DP-3", mode = "1920x1080@144", position = "2560x0", scale = 1 })
```

## Requirements

- Rust
- Hyprland 0.55+
- `hyprctl` available in `PATH`
- A running Hyprland session for monitor detection

## Build

```sh
cargo build --release
```

The binary will be available at:

```text
target/release/hyprmonitor
```
