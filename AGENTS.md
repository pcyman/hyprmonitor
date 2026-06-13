# Agent Notes

## Project Purpose

`hyprmonitor` is a Rust CLI utility for managing Hyprland monitor profiles.

It detects monitors with `hyprctl -j monitors all`, saves named profiles, generates Hyprland 0.55+ Lua monitor declarations, and writes profiles to the user's Hyprland monitor config file.

The primary UX goal is quick monitor layout/profile management using relative placement prompts and commands, without requiring users to manually derive Hyprland `position` values.

## Hyprland Assumptions

- Target Hyprland 0.55+ only.
- Monitor config output should be Lua using `hl.monitor({ ... })`.
- Do not add old hyprlang `monitor = ...` syntax unless explicitly requested.
- The apply target is `~/.config/hypr/monitors.lua` by default.
- Saved profiles live at `~/.config/hyprmonitor/profiles.toml` by default.
- `apply` writes the generated Lua file and backs up an existing monitor file to `monitors.lua.bak`.

## Profile Output Names

Profiles should use Hyprland output names like `DP-1`, `DP-3`, or `eDP-1` for the `output` field.

Do not switch generated profiles back to `desc:...` selectors by default. The user explicitly prefers reusable output names over description selectors.

The code may still expose or accept `desc:...` selectors for lookup/display where useful, but profile generation should keep output names.

## Repository Layout

```text
src/main.rs      Entry point, delegates to cli::run
src/cli.rs       clap command definitions and top-level command handling
src/config.rs    Default path resolution
src/hyprctl.rs   hyprctl command execution and JSON parsing entry point
src/monitor.rs   Monitor model, mode parsing, refresh formatting
src/profile.rs   Profile store, monitor rules, TOML persistence, Lua generation
src/layout.rs    Relative placement and logical size calculations
src/wizard.rs    Interactive guided profile creation
README.md        User-facing overview and examples
```

## Important Commands

Format:

```sh
cargo fmt
```

Check formatting:

```sh
cargo fmt -- --check
```

Run tests:

```sh
cargo test
```

Show CLI help:

```sh
cargo run -- --help
```

Show default paths:

```sh
cargo run -- paths
```

Useful manual smoke tests:

```sh
cargo run -- list
cargo run -- show DP-1
cargo run -- wizard --profile test --dry-run
cargo run -- apply test --dry-run
```

## Dependency Notes

The local environment has used Cargo 1.83. Some newest crate releases may require Edition 2024 support and fail to resolve with this Cargo version.

Current dependency choices intentionally include compatible pins, notably:

```toml
clap = { version = "=4.5.23", features = ["derive"] }
indexmap = "=2.7.1"
```

Do not casually remove these pins unless verifying with the local toolchain.

## Layout Logic

Hyprland monitor positions are based on logical dimensions:

```text
logical_width = mode_width / scale
logical_height = mode_height / scale
```

Transforms `1`, `3`, `5`, and `7` swap width and height.

Relative placement lives in `src/layout.rs`. Keep this logic isolated and covered by tests when changing it.

## Wizard Behavior

The wizard should remain simple and fast:

- Detect monitors.
- Ask for profile name if not provided.
- Ask for the primary monitor.
- Place, mirror, or disable each remaining active monitor.
- Preserve currently disabled monitors as disabled when the user agrees.
- Save the profile.
- Optionally write `monitors.lua` or print generated Lua with `--dry-run`.

Avoid making the wizard feel like a full TUI unless the user explicitly asks for that direction.

## Editing Guidelines

- Keep user-facing wording neutral and professional.
- Prefer small, focused changes.
- Keep profile serialization backward-compatible if existing profile files could be affected.
- Use `cargo fmt -- --check` and `cargo test` after Rust changes.
- Do not write to the real `~/.config/hypr/monitors.lua` during tests or verification unless the user explicitly asks.

## Current CLI Commands

```text
list       List monitors detected by Hyprland
show       Show details for one monitor
save       Save the current Hyprland monitor state as a profile
profiles   List saved profiles
generate   Print generated Hyprland 0.55 Lua monitor config
apply      Write a saved profile to monitors.lua
wizard     Guided profile creation
paths      Print the files hyprmonitor will read/write
```

## Testing Notes

Existing tests cover:

- Available mode parsing with `Hz` suffixes.
- Parsing representative Hyprland monitor JSON shape.
- Relative placement with alignment.
- Lua monitor rule generation.
- Saved profile output names using `DP-1` style names.

Add tests around changes to parsing, layout math, generated Lua, and profile compatibility.
