# Canvas, visual effects, and direct rendering

These patterns target rsille 3.1.0. Use `rsille::tui::prelude::*` for embedded
graphics and widgets; use `rsille::{canvas, render}` for standalone drawing.
`Canvas` produces Unicode characters; `RasterCanvas` stores opaque RGB pixels
and uses Sixel for terminal presentation. They are separate rendering paths,
not interchangeable encodings or automatic fallbacks.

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

## Embed an RGB raster with Sixel

The `sixel` Cargo feature is enabled by default in 3.1.0. With
`default-features = false`, enable `features = ["sixel"]` for terminal raster
output. Construction, drawing, importing pixels, and headless sampling work
without it. There is **no automatic Unicode fallback**: unsupported native
presentation returns an error. Text-only frames need no raster configuration.
Sixel uses a fixed RGB332 palette (3 red, 3 green, 2 blue bits), not lossless
24-bit output; the stored RGB source is unchanged. Output currently sends one
positioned tile per visible terminal cell, so large raster areas can be costly.

### Verify the host before configuring it

`RasterCapabilities` flags are assertions about the entire terminal/multiplexer
path, not capability detection or requests to enable terminal features. Defaults
are unknown/false. Measuring cell pixels does **not** establish Sixel support.

| Requirement | Fullscreen | Inline |
| --- | --- | --- |
| `sixel = true` | Sixel DCS and RGB palette definitions pass intact | Same |
| `no_scroll = true` | Positioned graphics keep their origin, do not scroll, and retain colors after later palettes | Same |
| Valid `cell_pixels: Some(...)` | Required | Required |
| Screen/erase behavior | Active alternate screen and `reliable_erase = true`: ED 2 erases graphics and text | `reliable_inline_erase = true`: EL 2 erases graphics/text only on the addressed row; graphics follow text scrolling |

Inline owns complete rows, not just the widget's columns, including trailing
rows reserved for partial six-pixel-band padding. Fullscreen adjusts bottom tile
anchors with transparent prefixes to fit complete bands. In both modes, unset
padding bits must preserve neighboring content; fullscreen prefixes must also
preserve text/graphics. Verify bottom-edge behavior, not just whether an image
appears. Use actual metrics such as 10×20; do not round cell heights to multiples
of six. Alternate-screen erasure does not imply safe inline erasure.
Appended-newline raster output and character-effect composition of raster content
are unsupported. Do not apply the Unicode visual effects below to raster content.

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

Store the result as `Some(pixels)` in the configuration. Rendering never discovers
or refreshes it. Restart/re-measure before input after font/DPI changes, or supply
an updated, validated explicit measurement. A 960×648-pixel text area over a
120-column × 36-row grid means **8×18 pixels per cell**, not 120×36. Font point
sizes and Unicode sample counts are not physical cell metrics. Do not guess a
convenient value when discovery fails.

### Construct once, reuse the source in the widget

This complete fullscreen example assumes you have verified the fullscreen host
requirements above. The `true` flags below assert that verification; the startup
probe only measures pixels. Escape exits. Automatic measurement failure is
propagated rather than replaced with a guessed size or a character renderer.

```rust
use std::{error::Error, sync::Arc};
use rsille::tui::prelude::*;

fn main() -> Result<(), Box<dyn Error>> {
    // Before App::run or any other terminal input reader.
    // Use Some(CellPixels { width, height }) instead for measured overrides.
    let pixels = CellPixels::resolve(None)?;
    let output = RasterOutput {
        capabilities: RasterCapabilities {
            sixel: true,
            reliable_erase: true,
            reliable_inline_erase: false, // Not asserted by this fullscreen example.
            no_scroll: true,
            cell_pixels: Some(pixels),
        },
    };

    let background = Rgb(8, 13, 25);
    let mut image = RasterCanvas::new(320, 180, background)?;
    image.fill_rect(20, 20, 100, 60, Rgb(255, 160, 32));
    image.line(0, 179, 319, 0, Rgb(80, 220, 240));
    let image = Arc::new(image);

    App::new(image)
        .mode(Mode::Fullscreen)
        .raster_output(output)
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
        .build()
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
frame: visible cache misses draw onto a fresh background. Change `.revision(...)`
when captured drawing inputs change; changing the closure alone is insufficient.
Keep `.key(...)` stable. Source dimensions/background also invalidate the cache;
layout, scale, and alignment changes only change presentation. For shared sources,
revision/invalidate does not mutate pixels; replace the snapshot instead.

### Low-level integration and headless checks

The types are also exported through `rsille::raster` / `rsille::render::raster`;
output settings live in `rsille::render::raster::output`, with the compatibility
alias `rsille::render::raster_output`. Low-level builders accept
`render::Builder::raster_output(output)`. A standalone `build_render` does not
enter an alternate screen: the caller must establish the configured terminal
modes; setting capability flags does not do so. Prefer `App` for managed setup.

`Runtime::step`/`frame` can verify layout, clipping, raster metadata, source reuse,
and interaction without native output. Frame text contains opaque background
placeholders, **not a Unicode preview**. Successful headless checks do not verify
Sixel encoding delivery, physical metrics, palette stability, erasure, or scrolling
in a real terminal/multiplexer. In a checkout, run:

```sh
cargo run --example sixel_windows -- --headless
cargo run --release --features sixel --example sixel_windows
```

The second command requires a verified host. See the example's `--help` for
measured `--cell-pixels WxH` overrides and its guard against mistaking terminal
grid dimensions for cell pixels. Its native mode is fullscreen; it does not
silently fall back or offer an inline mode.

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

Raster sources in an rsille checkout: `src/render/raster/{canvas,output}.rs`
(construction, sampling, scale units, capability validation and metric resolution),
`src/render/raster/{presenter,sixel}.rs` (native output),
`src/tui/widgets/display/raster_canvas.rs` (widget source caching),
`src/tui/app.rs` and `src/render/builder.rs` (`raster_output` integration), and
`examples/sixel_windows.rs` (startup checks and real/headless window interaction).
Regression coverage lives in `src/render/raster/render_tests.rs` and the widget
and example test modules.

Unicode/effects sources in an rsille checkout: `src/tui/widgets/display/{canvas,world_canvas}.rs`,
`src/tui/widgets/motion/visual.rs`, `src/canvas/{canvas,encoding}.rs`, and
`src/render/{builder,draw_update,event_loop}.rs`. For further patterns, inspect
`packages/tui/examples/widgets/canvas.rs` and `examples/lumen/src/art.rs` in the
[upstream repository](https://github.com/nidhoggfgg/rsille).
