---
name: rsille
description: Build and test Rust terminal applications and graphics with rsille. Use for TUI widgets and input, Unicode Canvas and RasterCanvas drawing, direct rendering with rsille-render, or interactive overlays on a live shell.
---

# Develop with rsille

Use `rsille = "3.4.3"` for the current public API. In an existing project,
check `Cargo.lock` for the resolved component versions.

## Choose the entry point

| Task | Public API |
| --- | --- |
| Controls, layout, focus, and input | `rsille::tui::prelude::*` and `App` |
| Float a widget or graphic over a running shell or child program | Enable the `overlay` feature and use `rsille::overlay::Session`. See the [shell overlay guide](references/shell-overlay.md). |
| Draw Unicode graphics | `rsille::canvas::Canvas` works standalone. Use the `canvas(...)` widget to embed a drawing in a TUI. |
| Draw RGB pixels | `rsille::raster::RasterCanvas` works offscreen or with the renderer. Use `raster_canvas(...)` to embed it in a TUI. |
| Paint terminal cells or run a custom scene without widgets | `rsille::render` provides `Buffer`, `Chunk`, `Draw`, and `Builder`. |

The component crates are `rsille-canvas` for Unicode drawing, `rsille-render`
for rendering and raster pixels, and `rsille-tui` for widgets. On the umbrella
crate and renderer, the default `raster` feature
provides `RasterCanvas` and Kitty/Sixel output. Text and Unicode Canvas also
work with the umbrella crate's default features disabled.

Optional companion packages are listed in the [extension reference](references/extensions.md).

## Discover components before implementing UI

When choosing or adding a UI component, first read the
[component catalog](references/components.md). It maps user-facing needs to the
built-in controls, collections, content viewers, navigation, layouts, windows,
and visual wrappers, with constructors, important callbacks, and example links.
It also distinguishes drawable widgets from state and command helpers.

Match the requested behavior to a catalog entry, then consult its example or
source for the methods you need. For example, searchable choices use `select`,
command search uses `command_palette`, tabular data uses `data_table`, and large
custom row sets use `VirtualList`. The starter is only one composition of the
available widgets, not the inventory.

If no entry matches, check the resolved version's public exports before concluding
that a component is unavailable. Compose existing widgets or implement the missing
behavior with Canvas/a custom `Widget` as appropriate; do not guess a constructor
from another framework. The catalog records useful composition routes too.

## Start or extend an application

For a new application, copy [assets/starter](assets/starter) into the requested
project directory and adapt its package name, state, messages, and view. It
contains a controlled text field, a gradient counter button with a looping
light sweep, an explicit exit action, and a headless interaction test.
It uses a registry dependency and does not require
the rsille repository. Its empty `[workspace]` makes it an independent project;
remove that section when deliberately adding it to an existing Cargo workspace.
In an existing application, borrow only the relevant pieces.

Keep application data in state, describe widgets in `view(&State)`, and handle
messages in `update(&mut State, Msg, &mut UpdateCtx<Msg>)`. Use `ctx` to schedule
work and request exit; update does not return a command. Configure services,
subscriptions, input, theme, and mode **before** `.update(...)`:

```rust
use rsille::tui::prelude::*;

fn main() -> WidgetResult<()> {
    let exit = App::new(0_u32)
        .mode(Mode::Inline)
        .update(|count, (), _ctx| *count += 1)
        .view(|count| button(format!("Count: {count}")).on_click(|| ()))
        .run()?;
    println!("Final count: {}", exit.state);
    Ok(())
}
```

Fullscreen is the default. Use `Mode::Inline` for small interfaces in the normal
screen. Let the runtime own terminal setup, input, and cleanup; print final
output after `run()` returns. Use `.run_async().await` inside an existing Tokio
runtime with the time driver enabled.

### Common API quick reference

Builder names are not uniformly prefixed: use the exact methods below, not
inferred aliases such as `App::theme(...)`. These are TUI `App` methods, not
methods on the separate `rsille::render::Builder`.

| Need | Actual API (before `.update(...)`) |
| --- | --- |
| Presentation | `.mode(Mode::Inline)` or `.mode(Mode::Fullscreen)` |
| Fixed theme | `.with_theme(Theme::dark())` or `.with_theme(Theme::light())` |
| Theme from state | `.with_theme_from(\|state\| ...)` returning `Theme` |
| Fullscreen raster | `.raster_backend(RasterBackend::Auto)` or `.raster_session(session)` |
| Inline raster | `.mode(Mode::Inline).inline_raster_session(session)` after startup negotiation. See the [graphics reference](references/graphics.md#configure-kitty-or-sixel-output). |
| Quit key | `.with_quit_key(KeyCode::Char('q'))` |
| Quit key with modifiers | `.with_quit_key_event(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL))` |
| Explicit exit only | `.disable_quit_key()`; call `ctx.exit()` in update |
| Shortcut | `.on_key(KeyCode::Char('s'), \|\| Msg::Save)` |
| Raw input observation (non-consuming) | `.on_input(\|event\| ...)` returning `Option<Msg>` |
| Mode-dependent commands after widget handling | `.with_commands_from(\|state\| ...)` returning `CommandRouter<Msg>` |
| Subscriptions | `.subscriptions(\|state\| ...)` returning `Subscription<Msg>` |
| Animation callback | `.on_frame(\|frame: FrameInfo\| ...)` returning `Msg` |
| Disable mouse capture | `.disable_mouse_capture()` |

After configuration, use `.update(update).view(view)`, then `.run()?`,
`.run_async().await?`, or `.build().size(columns, rows)` for headless testing.
For widget sizing, consult the [per-component layout table](references/components.md#sizing-and-layout-methods)
before using `.width(...)`, `.height(...)`, or `.flex(...)`; these are not
universal methods on `Widget`.

### Color is rsille's own type

`Color` from `rsille::tui::prelude::*` is **`rsille::tui::style::Color`**, not
`crossterm::style::Color`. Its complete variant list is:

| Kind | Variants |
| --- | --- |
| Named terminal colors | `Black`, `Red`, `Green`, `Yellow`, `Blue`, `Magenta`, `Cyan`, `White` |
| True color | `Rgb(u8, u8, u8)` (tuple fields, not `{ r, g, b }`) |
| Terminal palette | `Indexed(u8)` |

There is no `DarkGrey`, `Grey`, `DarkRed`, or `Reset` variant. For an explicit
gray, use e.g. `Color::Rgb(128, 128, 128)`; use `Color::Indexed(index)` for a
terminal palette entry. Named/indexed appearances depend on the terminal palette;
`Red`, `Green`, `Yellow`, `Blue`, `Magenta`, and `Cyan` map to crossterm's `Dark*`
colors. For example, `label("Muted").fg(Color::Rgb(128, 128, 128))` uses the TUI
color type. Raster pixels instead use `rsille::raster::Rgb`.

### Rust 2024: view lifetime capture

Rust 2024 return-position `impl Trait` implicitly captures input lifetimes,
even when the widget owns cloned data. rsille requires a fixed, `'static` widget
type independent of the `&State` borrow. For non-generic view functions that do
not borrow state, use `fn view(state: &State) -> impl Widget<Msg> + use<>` to
exclude that capture; `+ 'static` alone is not an equivalent capture restriction.
Widgets and their callbacks must still own their data. If `run` or `build`
appears unavailable, inspect the trait-bound errors and check the view's lifetime
capture and `'static` requirement before assuming the method is missing.

## Read the relevant reference

- For widgets, layouts, identity, background tasks, subscriptions, input routing,
  and deterministic tests, read [references/application.md](references/application.md).
- For edit/browse modes or keys shared by editors and navigation, read
  [references/modal-input.md](references/modal-input.md): a complete example with
  headless assertions and guidance on observation, handling, and consumption.
  Do not use `on_input` as an exclusive command handler; emitting a message there
  does not prevent the same key from reaching widgets or shortcuts.
- For canvas coordinates, Unicode encodings, pixel drawing, and Kitty/Sixel
  output, read the [graphics guide](references/graphics.md).
- For frame buffers, bounded drawing, and custom event loops without a widget
  tree, read the [renderer guide](references/render.md).

Do not assume APIs from other TUI frameworks: composition uses
`col().child(...)`, `row().child(...)`, and `panel().child(...)`; sizing methods
depend on the concrete widget. Persistent inputs need stable keys and must
receive their changed values back from application state. Closures stored in
widgets own their captures instead of borrowing the transient `&State`.

## Verify the user flow

Run `cargo fmt --check`, `cargo check`, and `cargo test` in the application.
Adapt checks to its enabled features. With the bundled starter, `cargo test`
replays Unicode paste, focus movement, button activation, resize, and exit
without opening a terminal.

Use `.build().size(columns, rows)` and `step(&[Event])` to test meaningful input
paths and inspect state, focus, and rendered cells. Use `ManualClock` and
`ManualExecutor` for scheduled work; see the application reference. Exercise
relevant narrow layouts and Unicode data. When a TTY is available, also check
the actual interaction and terminal restoration. Headless checks do not prove
that a particular terminal supports Kitty or Sixel, graphics erasure, key releases, colors, or glyph widths;
report what was actually verified.

## Resolve unfamiliar APIs from source

The bundled material is sufficient to start without a framework checkout. For
an unfamiliar widget or advanced behavior, inspect source matching the resolved
dependency version (a local checkout, Cargo's downloaded sources, or the
[upstream repository](https://github.com/nidhoggfgg/rsille)). Prefer actual
signatures over guessing builder methods. Run
`cargo metadata --format-version 1` in the consumer project and use the
`manifest_path` of the resolved component crate to locate its implementation.
The umbrella crate's `src/lib.rs` contains the re-exports.

In the framework checkout, look under `packages/rsille-tui/src/` for
`prelude.rs`, widgets, layouts and application lifecycle, and under
`packages/rsille-render/src/raster/` for protocols and pixel storage.
The [TUI example index](https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/README.md)
groups examples by feature. Run the workflow example from the repository root:

```sh
cargo run -p rsille-tui --example workflow -- --headless
```

Standalone apps such as `examples/lumen/` and `examples/minecraft/` have
their own Cargo manifests. Use `cargo run --manifest-path examples/lumen/Cargo.toml`
for that project.
