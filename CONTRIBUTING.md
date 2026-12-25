# Contributing to meow

Thanks for helping out. meow is young and small, so focused changes are the easiest to review and merge.

## Ground rules

- Be kind. Everyone here follows the [Code of Conduct](CODE_OF_CONDUCT.md).
- Open an issue before starting anything large, so we can agree on the approach first.
- Keep pull requests small. One idea per pull request.
- Report security problems privately as described in [SECURITY.md](SECURITY.md), never in public issues.

## Getting set up

You need a recent stable Rust toolchain.

On Ubuntu or Debian, install the system libraries first:

```
sudo apt install build-essential pkg-config libfontconfig1-dev libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev libvulkan1 mesa-vulkan-drivers
```

Windows needs nothing beyond Rust.

Then:

```
git clone https://github.com/omnifla/meow.git
cd meow
cargo test --features desktop
cargo run --example hello_window --features desktop
```

If you have [just](https://github.com/casey/just), `just test`, `just check`, `just fmt`, and `just run hello_window` wrap the common commands.

## Project layout

```
src/base        core types: geometry, events, the Widget trait
src/layout      flex layout, a wrapper around taffy
src/platform    windowing and input (winit), behind the desktop feature
src/reactive    signals and dependency tracking
src/render      the Painter trait and the wgpu renderer
src/style       colors
src/widgets     Panel, Text, Button, TextInput, Flex, Scroll
src/clipboard   hand-off for copy and cut
tests           integration tests
examples        runnable demos
```

## Feature flags

- `wgpu`: the GPU renderer
- `winit`: window and input handling
- `desktop`: turns on both, plus clipboard support
- `a11y`: reserved for accessibility, not implemented yet

The core crate builds without any of them.

## Writing code

- Run `cargo fmt` before committing. `cargo clippy --all-targets --all-features -- -D warnings` should pass.
- Prefer the simplest solution that works, and add an abstraction only once there is a second use for it.
- Comment only where the logic is not obvious.
- Widgets implement `Widget` (`measure`, `paint`, and optionally `event`) and draw only through `Painter`, so they stay independent of the renderer.
- Text bindings must read signals and nothing else, because dependency tracking relies on it.

Adding a widget usually means: a new file in `src/widgets`, an export in `src/widgets/mod.rs`, tests, and a use in an example.

## Tests

`cargo test --features desktop` must pass.

Test widget logic without a window by feeding events directly and recording what a fake `Painter` receives. `tests/it/button.rs` and `tests/it/scroll.rs` show the pattern. All tests share one binary, so add a new file as a `mod` in `tests/it/main.rs`.

## Debugging graphics

- `MEOW_PROFILE=1` prints the chosen GPU adapter and per-second frame timings.
- If the default adapter is a software renderer, meow falls back to OpenGL on its own. To force a backend, set `WGPU_BACKEND` to `vulkan`, `dx12`, `metal`, or `gl`.
- Bug reports about rendering should include your OS, GPU, and the `adapter:` line printed by `MEOW_PROFILE=1`.

## Pull requests

1. Branch from `main`.
2. Describe what changed and why.
3. Add a screenshot or short recording for anything visual.
4. Make sure tests, `cargo fmt`, and clippy pass.

Contributions are licensed under the project's MIT license.