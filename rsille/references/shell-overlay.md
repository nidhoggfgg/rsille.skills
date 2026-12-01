# Draw over a live shell

Enable the feature in the application's manifest. It also enables raster support.

```toml
[dependencies]
rsille = { version = "3.4.3", features = ["overlay"] }
```

Build the widget runtime with `.build()` and give it to `WidgetOverlay` with a
size in terminal cells. The session owns the terminal and runs the child in a
Unix PTY or Windows ConPTY. This counter accepts clicks while the shell keeps
keyboard input. Press Ctrl+] to detach, or exit the shell.

```rust
use rsille::overlay::{Anchor, Session, WidgetOverlay};
use rsille::tui::prelude::*;

fn main() -> std::io::Result<()> {
    let app = App::new(0_u32)
        .update(|count, (), _| *count += 1)
        .view(|count| button(format!("Clicks: {count}")).on_click(|| ()))
        .build();
    let counter = WidgetOverlay::new(app, (18, 3))
        .anchor(Anchor::TopRight)
        .primary_screen_only();
    Session::new().mouse(true).run(counter)?;
    Ok(())
}
```

- Use `.primary_screen_only()` to hide a widget and release its mouse hit area
  when the child enters the alternate screen, including in Kitty sessions.
  For a panel with a title row, `.draggable_title()` makes that row a drag handle.
- Map shell activity to app messages with `WidgetOverlay::on_shell`. The Unix
  hooks report prompt, command and completion events for bash, fish and zsh.
  Live line edits come from zsh. A child started with `Session::command` does
  not install shell hooks.
- To send bytes to the child from a widget action, capture an
  `std::sync::mpsc::Sender<Vec<u8>>` in the update closure and pass its receiver
  to `Session::run_with_input`. See the [button example](https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-overlay/examples/yes_engineer.rs).
- The session clears its screen on startup and resize so it can restore the
  text under a moving overlay. Choose `.alt_screen(true)` to preserve the
  caller's scrollback.

For a sprite or custom drawing, implement `Overlay::draw` and `Overlay::hide`.
Write to the supplied buffer and use `Context::erase` to restore covered cells.
Request Kitty or Sixel with `Session::graphics`, or pass a negotiated inline
session to `Session::raster_session`. A Kitty overlay can implement
`invalidate_placements` to re-place resident images after a scroll or clear,
and `invalidate` to recover when the uploaded image itself is lost.
See the [overlay examples and platform notes](https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-overlay/README.md).
