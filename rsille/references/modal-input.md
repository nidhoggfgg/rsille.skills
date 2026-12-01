# Modal input: editing and browsing without double handling

Use this pattern when a text editor shares keys with navigation or drawing
commands. These APIs match rsille 3.4.3; verify the resolved version before
adapting them. Here “modal” means edit/browse modes, not a modal popup.

## Choose the right input layer

For ordinary keyboard input, the relevant order is observation → widget routing
→ unhandled-key commands/shortcuts. An observer's message is queued; it does not
change the widget tree before that same event reaches widgets.

| Mechanism | Meaning and recommended use |
| --- | --- |
| `App::on_input` returning `Some(msg)` | Observe without consuming. Use for diagnostics, capabilities, focus loss, or independent held-key tracking, not exclusive editor/navigation commands. |
| `EventCtx::emit_notification(msg)` | A widget observation; neither marks handled nor stops propagation. |
| `EventCtx::emit(msg)` / `set_handled()` | Mark widget input handled, suppressing subsequent global commands/shortcuts. Widget propagation still continues; ancestors should check `was_handled()`. |
| `EventCtx::stop_propagation()` | Mark handled and stop further widget propagation after this handler. Combine with `emit` when a custom widget must exclusively own input. |
| `App::with_commands_from` | Rebuild available commands from state after updates. Prefer this for mode-dependent command bindings. A matched command consumes the remaining shortcut path, but runs **after** widgets. |
| `App::on_key` / `on_hotkey` | Shortcuts for input widgets leave unhandled. These are not pre-widget interceptors; `on_key` handles Press and Repeat, not Release. |

There is no general pre-widget consuming callback on `App` analogous to
`on_input`. If interception before a focused child is required, implement a
wrapper `Widget::handle_event` in the Capture phase and explicitly emit/stop
propagation for owned keys. Do not run the same action in Capture and Bubble.
Do not confuse `EventCtx::emit` with `UpdateCtx::emit`: the latter queues a
message and cannot consume an already-dispatched terminal event.

## Complete editor/navigation example

This intentionally displays only a navigation offset, keeping drawing APIs out
of the input example. A real canvas can use `offset` to set its viewport.

- Editing: the text input owns text and Enter; no navigation commands exist.
- Enter: `on_submit` switches to browsing, replacing the input with a label.
- Browsing: `h`/`l` move; `i` returns to editing. No input exists to insert `i`.
- `on_input` only counts key presses. Its observation coexists with processing
  but cannot change text, move the viewport, or switch modes.
- Release never performs an action. Repeat is accepted by the built-in editor
  and command router. A held `i` can therefore type subsequent repeats after
  returning to editing; this example does not promise held-key suppression.
  If that policy is required, use a consuming widget route with an explicit
  Press/Repeat/Release policy, and account for terminals without release support.

Use this as `src/main.rs` in an application depending on `rsille = "3.4.3"`.
Run normally for interaction, or with `cargo run -- --headless` for assertions.
Escape exits through the default quit key.

```rust
use rsille::tui::prelude::*;

#[derive(Default)]
struct State {
    browsing: bool,
    text: String,
    offset: i32,
    observed_presses: usize,
}

enum Msg {
    ObservedPress,
    Edit(String),
    Browse(String),
    EnterEdit,
    Move(i32),
}

fn commands(state: &State) -> CommandRouter<Msg> {
    let mut router = CommandRouter::new();
    if state.browsing {
        router
            .register("edit", "Edit expression", || Msg::EnterEdit)
            .hotkey(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE));
        router
            .register("left", "Move left", || Msg::Move(-1))
            .hotkey(KeyEvent::new(KeyCode::Char('h'), KeyModifiers::NONE));
        router
            .register("right", "Move right", || Msg::Move(1))
            .hotkey(KeyEvent::new(KeyCode::Char('l'), KeyModifiers::NONE));
    }
    router
}

fn update(state: &mut State, msg: Msg, _ctx: &mut UpdateCtx<Msg>) {
    match msg {
        Msg::ObservedPress => state.observed_presses += 1,
        Msg::Edit(text) if !state.browsing => state.text = text,
        Msg::Browse(text) if !state.browsing => {
            state.text = text;
            state.browsing = true;
        }
        Msg::EnterEdit if state.browsing => state.browsing = false,
        Msg::Move(delta) if state.browsing => state.offset += delta,
        _ => {}
    }
}

fn view(state: &State) -> Box<dyn Widget<Msg>> {
    let content: Box<dyn Widget<Msg>> = if state.browsing {
        label(format!("Expression: {}", state.text)).into_widget()
    } else {
        text_input()
            .key("editor")
            .value(&state.text)
            .on_change(Msg::Edit)
            .on_submit(Msg::Browse)
            .into_widget()
    };
    col()
        .child(content)
        .child(label(format!("Navigation offset: {}", state.offset)))
        .child(label(if state.browsing {
            "BROWSE: h/l move, i edits, Esc exits"
        } else {
            "EDIT: Enter browses, Esc exits"
        }))
        .into_widget()
}

fn key(code: KeyCode, kind: KeyEventKind) -> Event {
    Event::Key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = App::new(State::default())
        .on_input(|input| match input {
            InputEvent::Terminal(Event::Key(key)) if key.kind == KeyEventKind::Press => {
                Some(Msg::ObservedPress)
            }
            _ => None,
        })
        .with_commands_from(commands)
        .update(update)
        .view(view);

    if !std::env::args().any(|arg| arg == "--headless") {
        app.run()?;
        return Ok(());
    }

    let mut rt = app.build().size(60, 6);
    rt.step(&[key(KeyCode::Char('h'), KeyEventKind::Press)])?;
    assert_eq!(rt.focused_key(), Some("editor"));
    assert_eq!(rt.state().text, "h");
    assert_eq!(rt.state().offset, 0);
    assert_eq!(rt.state().observed_presses, 1);

    rt.step(&[key(KeyCode::Enter, KeyEventKind::Release)])?;
    assert!(!rt.state().browsing);
    rt.step(&[key(KeyCode::Enter, KeyEventKind::Press)])?;
    assert!(rt.state().browsing);
    assert_eq!(rt.focused_key(), None);

    rt.step(&[key(KeyCode::Char('l'), KeyEventKind::Release)])?;
    assert_eq!(rt.state().offset, 0);
    rt.step(&[key(KeyCode::Char('l'), KeyEventKind::Press)])?;
    assert_eq!(rt.state().offset, 1);
    rt.step(&[key(KeyCode::Char('l'), KeyEventKind::Repeat)])?;
    assert_eq!(rt.state().offset, 2);
    assert_eq!(rt.state().text, "h");

    rt.step(&[key(KeyCode::Char('i'), KeyEventKind::Release)])?;
    assert!(rt.state().browsing);
    // One batch also verifies the mode/tree is updated between input events.
    rt.step(&[
        key(KeyCode::Char('i'), KeyEventKind::Press),
        key(KeyCode::Char('l'), KeyEventKind::Press),
    ])?;
    assert!(!rt.state().browsing);
    assert_eq!(rt.focused_key(), Some("editor"));
    assert_eq!(rt.state().text, "lh"); // Remounted editor starts at the beginning.
    assert_eq!(rt.state().offset, 2);
    assert_eq!(rt.state().observed_presses, 5);
    Ok(())
}
```

Removing the editor preserves its controlled text in application state, not its
widget-local cursor/selection/undo state; remounting initializes those again
(the cursor starts at the beginning in this example).
For retained editing state, choose a supported retention/focus strategy and test
that the inactive editor cannot receive keys or paste. Merely hiding its paint,
or filtering `Msg::Edit` in update, is not an input-routing policy.

The update guards above are defensive. Exclusivity comes from the active widget
tree and command set, not from ignoring messages after input has propagated.
When extending this example, also replay paste, focus changes, and any custom
Escape binding. Do not register the same navigation action in `on_input`.

Sources: [App](https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/src/app.rs),
[EventCtx](https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/src/widget.rs),
[runtime routing](https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/src/runtime/core.rs).
