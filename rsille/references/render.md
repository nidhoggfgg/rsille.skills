# Use the renderer without a widget tree

Import `rsille::render` in an application using the umbrella crate. For a
renderer-only project, depend on `rsille-render` and import `rsille_render`.

## Draw a frame

`Buffer` stores styled terminal cells. A `Chunk` borrows a rectangular region
of that buffer. Paint in columns and rows relative to the chunk's top-left
corner. `set_string` clips a single line at whole graphemes. Use `set_text`
for multiple lines.

Implement `Draw` on the state you want to show. Paint all visible content on
each call. Keep the same `Render` across calls so it can compare the new frame
with the previous frame and write the changes.

```rust
use rsille::render::{area::Size, chunk::Chunk, style::Style, Builder, Draw, DrawErr};

struct Meter(u8);

impl Draw for Meter {
    fn draw(&mut self, mut chunk: Chunk<'_>) -> Result<Size, DrawErr> {
        let reading = format!("{}%", self.0);
        chunk.set_string(0, 0, &reading, Style::default())?;
        Ok((reading.len() as u16, 1).into())
    }
}

fn main() -> std::io::Result<()> {
    let mut output = Vec::new();
    let mut renderer = Builder::new()
        .size((8, 1))
        .clear(false)
        .build_render(Meter(25), &mut output);
    renderer.render()?;
    renderer.thing_mut().0 = 75;
    renderer.render()
}
```

`build_render(scene, writer)` accepts any `Write`, including stdout or an
in-memory buffer as above. Set `.size((columns, rows))` because the default
buffer is empty. Use `.clear(false)` when the first frame should preserve the
surrounding screen. The caller owns terminal modes. To test cell contents
directly, call `Draw::draw` on a `Chunk::new(&mut buffer, area)?` and inspect
`buffer.get(position)`.

## Drive an interactive scene

Implement `Update` on the same scene. Handle the ordered input batch in
`on_events`, advance state in `update`, and return `Ok(true)` to request a
redraw. For a fullscreen app, call
`Builder::new().size((80, 24)).enable_all().build_event_loop(scene).run()`.
The event loop owns terminal setup and cleanup. Return `true` from
`should_quit` to exit. For periodic animation, set `.frame_limit(30)` on the
builder. Input can wake the loop between ticks.

The size returned by `Draw::draw` describes the painted content. To request
a new allocation in the event loop, implement `Update::required_size`.
For Unicode drawing or composing a raster image into a chunk, see the
[graphics guide](graphics.md#render-without-a-widget-tree).
