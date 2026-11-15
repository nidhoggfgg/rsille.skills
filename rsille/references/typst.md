# Formula rendering with rsille-typst

Use **rsille-typst 0.1.0** with **rsille 3.1.0** for rendered equations, plot
labels, or math previews. It is part of the rsille ecosystem, released as a
separate crate so ordinary applications do not depend on Typst. It compiles
Typst math in-process to an opaque RGB `RasterCanvas`; it is not a widget,
LaTeX converter, full-document renderer, or external CLI wrapper.

## Dependencies and fonts

```toml
[dependencies]
rsille = "3.1.0"
rsille-typst = "0.1.0"
# Optional source of fonts; alternatively supply your own font bytes.
typst-assets = { version = "=0.13.1", features = ["fonts"] }
```

The extension pins `typst` and `typst-render` to 0.13.1; match that version when
using `typst-assets`. It defines no feature switches and enables rsille's default
features, including `sixel`. Setting `default-features = false` on your direct
rsille dependency does not undo this: Cargo features are additive.

`MathRenderer::new(font_bytes, math_family)` loads supplied fonts once. There are
no implicit fonts, system-font discovery, or runtime downloads. The selected
family must include an OpenType MATH table. `typst-assets` needs its `fonts`
feature; otherwise its iterator is empty. You may instead load deployed fonts
or embed bytes with `include_bytes!`. Preserve the fonts' own license notices
and redistribution terms, independently of the crate's MIT license.

## Compile math once and retain the canvas

Supply **math-mode contents without outer `$ ... $` delimiters**. Use Typst
`frac(1, 2)`, `sqrt(x)`, or `sum_(k=1)^n k`, not LaTeX `\frac{1}{2}`.
This complete example generates pixels without a TTY or terminal output:

```rust
use rsille_typst::{MathRenderer, RenderOptions, Rgb};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let renderer = MathRenderer::new(
        typst_assets::fonts(),
        "New Computer Modern Math",
    )?;
    let options = RenderOptions {
        font_size: 20.0,
        foreground: Rgb(230, 230, 230),
        background: Rgb(24, 24, 24),
        max_pixels: 4 * 1024 * 1024,
        ..RenderOptions::default()
    };
    let result = renderer.render_with_diagnostics(
        "integral_0^1 x^2 dif x = frac(1, 3)",
        &options,
    )?;
    for warning in result.warnings {
        eprintln!("Typst warning: {}", warning.message);
    }
    let canvas = result.canvas;
    assert!(canvas.width() > 0 && canvas.height() > 0);
    Ok(())
}
```

Reuse the renderer for its fonts and store the resulting canvas in application
state. Compilation is synchronous: do not call it from `view`, a draw callback,
or every animation frame. For interactive edits, debounce compilation and use
background work; include a revision in results and reject stale revisions as
explained in [application.md](application.md). A task cancellation does not stop
Typst compilation. The extension does not cache formula results for you.

`render` returns a canvas and discards warnings; prefer `render_with_diagnostics`
when diagnostics matter. `Error::Compile` retains Typst diagnostics and hints,
but spans point at the template's `eval` call, not exact formula line/columns.
Typst 0.13.1 drops some immediate-eval warnings; not all warnings are recoverable.

## Compose with raster widgets

Use the **same validated `CellPixels` as the configured backend** to convert
source pixels to layout cells. This helper can be used by your application's view:

```rust
use rsille::tui::prelude::*;

fn formula_widget(
    canvas: RasterCanvas,
    cell_pixels: CellPixels,
) -> Result<impl Widget<()>, Box<dyn std::error::Error>> {
    let size = cell_pixels
        .size_for_pixels(canvas.width(), canvas.height())
        .ok_or("invalid cell metrics or terminal size overflow")?;
    Ok(raster_canvas::<()>(canvas)
        .scale(RasterScale::Original)
        .fixed(size.width, size.height))
}
```

`Original` preserves pixel size and clips when necessary; `Fit` scales to the
allocated widget area. Layout dimensions are columns/rows, not pixels or font
points. The canvas is opaque: choose a background matching the intended UI.
Defaults are 18 pt, 2 pixels/pt, black on white. Typst creates a single block
equation on an auto-sized zero-margin page; it does not crop to visible ink.

Configure `.raster_output(...)` before `.update(...)` on `App`. Follow the
[Sixel setup and capability contract](graphics.md#embed-an-rgb-raster-with-sixel)
for fullscreen or inline output. Neither font loading nor formula compilation
requires a terminal, but displaying the pixels requires a verified Sixel-capable
terminal/multiplexer, measured cell pixels, and the appropriate erase behavior.
There is no automatic character fallback; plain-text equations must be a
separate application choice. Terminal Sixel output quantizes to RGB332, even
though the rendered canvas retains RGB pixels.

For lower-level integration, use `Chunk::raster` and `RasterOptions`. The
[complete formula demo](https://github.com/nidhoggfgg/rsille/blob/main/packages/rsille-typst/examples/formula.rs)
shows inline output, startup measurement/overrides, resize, and exit handling.

## Resource boundaries and untrusted formulas

- `font_size` must be finite in `0.1..=4096`, `pixels_per_point` finite in
  `0.01..=16`, and `max_pixels` in `1..=16 * 1024 * 1024`.
- Output must be one page, each axis at most 16384 pixels, within the pixel
  budget. Lower `max_pixels` for small previews.
- This budget limits output pixels, **not total compilation memory or CPU**.
  Fonts, compiler data, and simultaneous RGBA/RGB buffers also consume memory.
- The Typst World denies file/import/package access and provides no current date.
  This is **not a strong sandbox**: valid `#` expressions, loops, or complex
  layouts can exhaust resources before raster checks.
- There is no timeout, cancellation, or process isolation. Render untrusted
  formulas in a separate process with host-enforced time/memory limits.
  Typst's process-global caches are not all cleared by dropping a renderer;
  rotate workers when strict long-term memory bounds matter.

## Verify the integration

Test successful rendering, bad input, colors, size budgets, and widget layout
without a terminal. A headless widget test inspects layout/raster metadata, not
Sixel encoding or real terminal compatibility. In a framework checkout:

```sh
cargo test -p rsille-typst
cargo run -p rsille-typst --example formula -- --headless
cargo run -p rsille-typst --example formula -- --headless --cell-pixels 10x20
```

The first demo mode uses synthetic layout metrics only; the second additionally
encodes Sixel into memory. Neither proves visual compatibility with the user's
terminal. Do not probe a terminal in headless tests or use synthetic metrics for
real output. These are repository commands, not consumer-project commands.
Typst is a substantial build dependency; on memory-constrained hosts use one
build job and consider disabling development/test debug information.

Sources: [extension README](https://github.com/nidhoggfgg/rsille/blob/main/packages/rsille-typst/README.md),
[API](https://docs.rs/rsille-typst/0.1.0/rsille_typst/), and
[implementation](https://github.com/nidhoggfgg/rsille/blob/main/packages/rsille-typst/src/lib.rs).
