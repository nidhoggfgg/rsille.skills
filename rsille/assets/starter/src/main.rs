use std::time::Duration;

use rsille::tui::prelude::*;

#[derive(Default)]
struct State {
    name: String,
    count: u32,
}

enum Msg {
    Rename(String),
    Increment,
    Quit,
}

fn update(state: &mut State, message: Msg, ctx: &mut UpdateCtx<Msg>) {
    match message {
        Msg::Rename(name) => state.name = name,
        Msg::Increment => state.count = state.count.saturating_add(1),
        Msg::Quit => ctx.exit(),
    }
}

fn view(state: &State) -> impl Widget<Msg> {
    let name = if state.name.is_empty() {
        "world"
    } else {
        &state.name
    };
    let counter = visual(
        button(format!("Count: {}", state.count))
            .key("count")
            .variant(ButtonVariant::Ghost)
            .on_click(|| Msg::Increment),
    )
    .gradient(
        Color::Rgb(70, 220, 255),
        Color::Rgb(240, 110, 255),
        GradientDirection::Horizontal,
    )
    .highlight_sweep()
    .animation(looping_visual_spec(Duration::from_secs(2)));

    col()
        .gap(1)
        .child(label(format!("Hello, {name}!")).bold())
        .child(
            text_input()
                .key("name")
                .placeholder("Your name")
                .value(&state.name)
                .on_change(Msg::Rename),
        )
        .child(
            row()
                .gap(1)
                .align_items(AlignItems::Center)
                .child(counter)
                .child(
                    button("Quit")
                        .key("quit")
                        .variant(ButtonVariant::Secondary)
                        .on_click(|| Msg::Quit),
                ),
        )
        .child(label("Tab: next  Enter: use  Esc: quit"))
}

fn main() -> WidgetResult<()> {
    let exit = App::new(State::default())
        .mode(Mode::Inline)
        .update(update)
        .view(view)
        .run()?;
    println!("Final count: {}", exit.state.count);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rsille::tui::runtime::ManualClock;

    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::empty()))
    }

    #[test]
    fn edit_count_resize_and_quit() -> Result<(), Box<dyn std::error::Error>> {
        let clock = ManualClock::default();
        let mut runtime = App::new(State::default())
            .mode(Mode::Inline)
            .with_clock(clock.clone())
            .update(update)
            .view(view)
            .build()
            .size(60, 14);

        runtime.step(&[Event::Paste("中文👨‍👩‍👧‍👦".into())])?;
        assert_eq!(runtime.focused_key(), Some("name"));
        assert_eq!(runtime.state().name, "中文👨‍👩‍👧‍👦");

        // Backspace removes one grapheme, including a multi-codepoint emoji.
        runtime.step(&[key(KeyCode::Backspace)])?;
        assert_eq!(runtime.state().name, "中文");

        runtime.step(&[key(KeyCode::Tab)])?;
        assert_eq!(runtime.focused_key(), Some("count"));
        runtime.step(&[key(KeyCode::Enter)])?;
        assert_eq!(runtime.state().count, 1);
        let frame = runtime.frame();
        let lines: Vec<String> = (0..frame.size().height)
            .map(|y| {
                (0..frame.size().width)
                    .filter_map(|x| frame.get((x, y).into()))
                    .map(|cell| cell.symbol().into_owned())
                    .collect()
            })
            .collect();
        assert_eq!(lines[0].trim_end(), "Hello, 中文!");
        assert!(lines.iter().any(|line| line.contains("Count: 1")));

        // With the counter focused, its light sweep advances without input.
        let before = frame.content().to_vec();
        clock.advance(Duration::from_millis(500));
        runtime.step(&[])?;
        assert_ne!(runtime.frame().content(), before);

        runtime.step(&[Event::Resize(32, 14)])?;
        assert_eq!(runtime.frame().size().width, 32);
        assert_eq!(runtime.focused_key(), Some("count"));
        assert_eq!(runtime.state().name, "中文");

        runtime.step(&[key(KeyCode::Tab)])?;
        assert_eq!(runtime.focused_key(), Some("quit"));
        assert!(runtime.step(&[key(KeyCode::Enter)])?.should_quit);
        let exit = runtime.into_exit();
        assert_eq!(exit.reason, ExitReason::Requested);
        assert_eq!(exit.state.count, 1);
        Ok(())
    }
}
