use meow::base::Size;
use meow::reactive::Signal;
use meow::style::Color;
use meow::widgets::{Button, ButtonStyle, Flex, Text};

const WHITE: Color = Color::rgba(1.0, 1.0, 1.0, 1.0);

fn main() {
    let count = Signal::new(0u32);

    let style = ButtonStyle {
        normal: Color::rgba(0.35, 0.6, 1.0, 1.0),
        hovered: Color::rgba(0.5, 0.72, 1.0, 1.0),
        pressed: Color::rgba(0.2, 0.4, 0.8, 1.0),
    };
    let button = Button::new(Size { width: 120.0, height: 40.0 }, style)
        .label(Text::new("Add one", 16.0, WHITE))
        .on_click({
            let count = count.clone();
            move || count.update(|n| *n += 1)
        });

    let label = Text::bind(24.0, WHITE, move || format!("Clicked {} times", count.get()));

    meow::platform::run(
        "counter",
        Flex::column().padding(16.0).gap(12.0).child(label).child(button),
    );
}