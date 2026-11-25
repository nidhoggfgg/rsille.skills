# Canvas, visual effects, and direct rendering

These patterns target rsille 3.3.1. Use `rsille::tui::prelude::*` for embedded
graphics and widgets; use `rsille::{canvas, render}` for standalone drawing.
`Canvas` encodes samples as Unicode cells. With the default `raster` feature,
`RasterCanvas` stores RGB pixels with optional transparency and presents them
using Kitty or Sixel. If the app needs a Unicode fallback, provide a Canvas view.

## Choose coordinates and encoding

| Space | Units and direction |
| --- | --- |
| Layout and renderer size | Terminal cells; x right, y down |
| Raw `Canvas` drawing | Samples; x right, y up |
| Canvas world viewport | Application units; x right, y up |
| `RasterCanvas` drawing | Source pixels; origin top-left, x right, y down |
| Raster destination | Physical pixels: allocated cells × measured pixels per cell |

| `Encoding` | Samples per cell | Suitable starting point |
| --- | --- | --- |
| `Braille` (default) | 2 × 4 | Curves, wireframes, dense points |
| `HalfBlock` | 1 × 2 | Independently colored upper/lower samples |
| `Quadrant` | 2 × 2 | Block graphics with more horizontal detail |

Terminal cells have one foreground and one background color. Braille and quadrant
encoding fit or combine sample colors; do not promise eight or four independent
colors per cell. `set_background` fills uncovered samples. Raw `Canvas` bounds
are inclusive terminal-cell bounds, not sample bounds; `set_bound((0, 9), (0, 3))`
selects 10 × 4 cells. `fixed_bound(true)` prevents automatic expansion.

## Embed a canvas in an application

The drawing callback receives a fresh, bounded canvas each render. Draw the whole
scene from application state; previous callback output does not persist. Prefer
`ctx.world(surface)` and an explicit viewport for plots or scenes that should keep
the same world extent as the terminal size or encoding changes.

```rust
use rsille::tui::prelude::*;

fn plot(viewport: CanvasViewport) -> impl Widget<CanvasPointer> {
    canvas::<CanvasPointer, _>(|surface, ctx| {
        let mut world = ctx.world(surface).color(Color::Cyan);
        for step in 0..160 {
            let x = step as f64 / 10.0;
            world.point(CanvasPoint::new(x, x.sin()));
        }
        world.line(CanvasPoint::new(0.0, 0.0), CanvasPoint::new(16.0, 0.0));
    })
    .encoding(Encoding::Braille)
    .viewport(viewport)
    .on_pointer(|pointer| pointer)
    .key("plot")
    .min_size(20, 6)
}
```

For example, pass `CanvasViewport::new(0.0, -1.5, 16.0, 3.0)`; its arguments
are lower-left x/y and positive width/height. In a larger app, map the pointer to
an application message, such as `.on_pointer(Msg::PlotPointer)`. `CanvasPointer`
contains `position`, `kind`, and `modifiers`; its position is the terminal-cell
center transformed through the same viewport as drawing. Store the viewport in
app state and handle panning, wheel zoom, and hit testing in `update`.
`viewport.pan(dx, dy)` translates it; `viewport.zoom_at(factor, anchor)` zooms in
for factors above one. Validate user-derived values: invalid, non-finite, or
non-positive viewport extents and zoom factors panic.

For direct sample painting, use `surface.set(...)` or `set_color(...)` with
`ctx.sample_width()`/`sample_height()`. `cell_width()`/`cell_height()` are different
units. Do not replace the supplied surface with a canvas of a different encoding:
`ctx.world(surface)` requires matching encodings. Capture owned scene data in
`move` callbacks when it must outlive `view`.

## Configure Kitty or Sixel output

Select the screen mode before installing the update and view callbacks.
Negotiation reads replies from the controlling terminal on Unix (including
macOS and WSL). It must finish before the first input reader in the process.
If the app will run multiple sessions, negotiate before the first one, including
a text-only session. Reuse a session only for the same terminal, mode and cell size.

- **Fullscreen.** Call `.raster_backend(RasterBackend::Auto)`. The managed runtime
  prefers Kitty, then Sixel. If negotiation fails, text frames can continue until
  a raster frame needs output. Select `Kitty` or `Sixel` explicitly to require
  that protocol at startup.
- **Inline.** Call `RasterBackend::Auto.negotiate_inline(pixels, timeout)?` and
  pass the result to `.mode(Mode::Inline).inline_raster_session(session)`.
  With rsille-render 0.1.1 (rsille 3.3.1), Auto prefers Kitty and falls back
  to advertised Sixel. If neither is available, negotiation returns an error.
  With render 0.1.0 (as shipped in 3.3.0), inline Auto selects only Kitty.
  Use `RasterBackend::Sixel.negotiate_inline(...)` on a verified Sixel-only host
  with that version.

On native Windows or with a custom writer, a host with verified capabilities
and measured cell pixels can pass a `RasterSession` to `.raster_session(...)`
or an `InlineRasterSession` to `.inline_raster_session(...)`. The last raster
setting on the builder wins. The explicit `.raster_output(RasterOutput { ... })`
path is also available for Sixel hosts. Its `RasterCapabilities` requires
`sixel`, `no_scroll`, and `cell_pixels: Some(measured)`, plus `reliable_erase`
for fullscreen or `reliable_inline_erase` for inline. Set these flags to match
the behavior of the terminal and any multiplexer in use.

Kitty retains full RGB and supports moving placements while reusing the uploaded
pixels. Sixel quantizes output to RGB332. Its protocol probe cannot test erase
or scroll behavior. For fullscreen Sixel, verify ED 2 clears graphics on the
alternate screen. Inline Sixel needs EL 2 to clear graphics on the addressed
row and images to scroll with the text. Both require stable palettes, transparent
six-pixel-band padding, and safe positioned output that does not scroll the
terminal. Inline output can reserve extra rows for that padding.

### Resolve physical cell dimensions at startup

- `CellPixels::resolve(Some(measured))` validates an explicit measurement without
  OS lookup or terminal queries, even after input starts. Dimensions must be
  1..=1024 on each axis and area at most 65,536 pixels per character cell.
- `CellPixels::resolve(None)` calls `probe` with a 500 ms query timeout.
  `CellPixels::probe(timeout)` first tries OS window metrics; invalid/unavailable
  metrics trigger a `CSI 16 t` query on Unix/WSL. The reply
  `CSI 6 ; height ; width t` already gives pixels per cell. Native Windows has no
  automatic discovery implementation; provide measured dimensions there.
- Probe **before any input reader**, including external Crossterm readers. The
  query requires stdin/stdout on the controlling terminal, may consume unrelated
  input, and late replies may reach the next reader. Managed rsille input having
  already initialized makes probing fail, even if its loop has ended.
- `CellPixels::from_terminal()` is OS-only and does not read input. It returns
  `None` for unavailable/zero/non-integral metrics; validate any result with
  `resolve(Some(...))` before storing it.

Pass `None` to negotiation for discovery, or supply measured pixels per cell.
A 960×648-pixel text area over a 120-column × 36-row grid means **8×18 pixels
per cell**. Read the selected metrics back with `session.cell_pixels()` when
sizing images. Re-measure after a font or DPI change.

### Construct once, reuse the source in the widget

This inline app negotiates before input starts and reuses its image across
redraws. Escape exits. For fullscreen, omit the inline negotiation and use
`.mode(Mode::Fullscreen).raster_backend(RasterBackend::Auto)` instead.

```rust
use std::{error::Error, sync::Arc, time::Duration};
use rsille::tui::prelude::*;

fn main() -> Result<(), Box<dyn Error>> {
    let session = RasterBackend::Auto.negotiate_inline(None, Duration::from_millis(500))?;
    let background = Rgb(8, 13, 25);
    let mut image = RasterCanvas::new(320, 180, background)?;
    image.fill_rect(20, 20, 100, 60, Rgb(255, 160, 32));
    image.line(0, 179, 319, 0, Rgb(80, 220, 240));
    let image = Arc::new(image);

    App::new(image)
        .mode(Mode::Inline)
        .inline_raster_session(session)
        .with_quit_key(KeyCode::Esc)
        .update(|_, _: (), _| {})
        .view(move |image: &Arc<RasterCanvas>| {
            raster_canvas::<()>(Arc::clone(image))
                .key("image")
                .background(background)
                .scale(RasterScale::Fit)
                .align_x(RasterAlign::Center)
                .align_y(RasterAlign::Center)
                .fixed(40, 12) // Terminal cells, not source pixels.
        })
        .run()?;
    Ok(())
}
```

`RasterCanvas::new(width, height, background)` is fallible and fixes the source
resolution. `from_pixels(width, height, background, Vec<Rgb>)` imports row-major
pixels; `from_rgb8(width, height, background, &[u8])` imports packed RGB bytes.
Lengths must match the dimensions exactly. Drawing clips at the source bounds;
`fill_rect(x, y, width, height, color)` uses half-open extents. Clones are cheap
copy-on-write snapshots. Keep a source in application state rather than rebuilding
pixels in every `view`. `raster_canvas`/`RasterCanvasWidget::new` accepts an owned
canvas or `Arc<RasterCanvas>`; to show edits, supply the updated snapshot.

Layout setters such as `.fixed(40, 12)` allocate **cells**. At measured 8×18 cell
pixels that is a 320×216 physical-pixel target, independent of the source's
320×180 resolution. `RasterScale::Fit` (default) preserves physical aspect ratio
and letterboxes; `Stretch` scales each axis independently; `Original` maps one
source pixel to one physical destination pixel, aligning or cropping instead of
scaling. Sampling is nearest-neighbor. Alignment defaults to centered, and
`.background(...)` sets the opaque presentation/letterbox color without recoloring
a shared source. Partial visibility crops the full presentation rather than
refitting it to the visible fragment. `pixels.size_for_pixels(width, height)`
rounds each axis up to an enclosing cell size; it neither probes nor validates
backend limits.

For cached procedural sources, use
`RasterCanvasWidget::<(), _>::from_draw(width, height, |surface, ctx| { ... })?`.
Its dimensions and `ctx.pixel_width()`/`pixel_height()` are fixed **source pixels**,
not the current widget size. Unlike `canvas(...)`, this callback is not run every
frame. On a visible cache miss the widget creates a fresh surface. Change `.revision(...)`
when captured drawing inputs change; changing the closure alone is insufficient.
Keep `.key(...)` stable. Source dimensions and the replacement-mode background also invalidate the cache;
layout, scale, and alignment changes only change presentation. For shared sources,
revision/invalidate does not mutate pixels; replace the snapshot instead.

### Compose transparent pixels

Use `RasterCanvas::new_transparent(width, height)?` for a sprite. Drawing marks
pixels visible and `clear_pixel(x, y)` makes them transparent again. To preserve
text or images in the current frame, draw the base first, then use
`raster_canvas(sprite).overlay()` or `Chunk::raster_overlay`. A procedural
`from_draw` widget in overlay mode starts with a transparent canvas on each cache
miss. Default replacement rendering (`Chunk::raster`) fills transparent pixels
with the configured background, including where text appeared in the previous frame.

### Direct output and headless checks

Use the corresponding raster setters on `rsille::render::Builder` for low-level
rendering. A standalone `build_render` writes to the supplied writer. The host
owns terminal modes, including the alternate screen for a fullscreen session.

For a host that writes Kitty output itself, keep one
`rsille::raster::output::KittyImage` per image. Position the cursor and call
`draw_offset` with RGBA pixels and an offset within that cell. To move the
uploaded image, position the cursor and call `place_offset`. Flush the output
and call `delete` during cleanup.

Use `Runtime::step` and `frame()` to inspect layout, raster layers and input
without a terminal. Text cells carry placeholders for replacement images.
Use a real terminal to check colors, scroll, erasure, and graphics placement.
From the framework root, run the canvas example or the inline plotter headlessly:

```sh
cargo run --manifest-path examples/canvas/Cargo.toml -- --headless
cargo run -p rsille-playground -- draw --headless
```

## Add effects without a second frame loop

Wrap the interactive widget itself so its input behavior remains available:

```rust
use std::time::Duration;
use rsille::tui::prelude::*;

fn animated_button() -> impl Widget<()> {
    visual(button("Run").on_click(|| ()))
        .key("run-effect")
        .gradient(Color::Cyan, Color::Magenta, GradientDirection::Horizontal)
        .highlight_sweep()
        .animation(looping_visual_spec(Duration::from_secs(2)))
}
```

The runtime schedules this animation. For application simulation, use
`App::on_frame` before `.update()` and advance state from `FrameInfo`; do not put
simulation or blocking work in a draw callback. `.progress(value)` drives an
effect manually and disables its `.animation(...)`; the last of these setters
wins. Stable `.key(...)` values preserve identity when dynamic siblings move or
change. Changing `.channel(...)` restarts the visual animation without changing
widget identity.

`.enter(VisualEffect::fade_in())` and `.exit(VisualEffect::fade_out())` attach
lifecycle effects. Keep stable keys for conditional/dynamic widgets so entering,
exiting, and surviving elements remain distinguishable. A frosted
`.backdrop(Backdrop::frosted().blur_radius(2).opacity(0.45))` samples lower layers
already painted into the same target; an outer offscreen wrapper creates a new
target and can change what is visible to that backdrop.

## Render without a widget tree

```rust
use rsille::{canvas::Canvas, render};

fn main() -> std::io::Result<()> {
    let mut surface = Canvas::new();
    for x in 0..160 {
        let x = x as f64;
        surface.set(x, 15.0 + (x / 10.0).sin() * 10.0);
    }
    render::Builder::new()
        .size((80, 10))
        .append_newline(true)
        .build_render(surface, std::io::stdout())
        .render()
}
```

`Builder` starts with an empty buffer: set `.size(...)`. `build_render` writes
output only, with screen clearing enabled by default; `.clear(false)` disables
that initial clear. It does not activate raw mode, capture input, or run a loop.
For append-only canvas output, `surface.print_on(&mut writer, false)` writes rows
with newlines without taking over terminal modes.

For an interactive low-level scene, implement `render::Draw` and `render::Update`,
then use `.size(...).enable_all().frame_limit(60).build_event_loop(scene).run()`.
`frame_limit` controls periodic polling, not a strict redraw cap. The loop owns
terminal setup and cleanup; return `true` from `Update::should_quit` for clean
application-driven exit. Use `run_async().await` inside an existing Tokio runtime
with its time driver enabled. Prefer TUI `App` when controls, focus, or layout
are needed rather than rebuilding those facilities around the low-level loop.

In the framework checkout, see `packages/rsille-render/src/raster/` for source
canvases, protocol negotiation, Kitty placements and Sixel presentation.
The embedded widgets live under `packages/rsille-tui/src/widgets/display/`.
Standalone Unicode canvas primitives and encodings live under
`packages/rsille-canvas/src/`. For a complete drawing example with a choice
of terminal backends, see the [canvas demo](https://github.com/nidhoggfgg/rsille/blob/v3.3.1/examples/canvas/README.md).
