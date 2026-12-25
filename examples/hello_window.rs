use meow::base::Size;
use meow::reactive::Signal;
use meow::style::{Color, Theme};
use meow::widgets::{Button, Flex, Panel, Scroll, Slot, Text, TextInput};

fn build_ui() -> Flex {
    let Theme { colors, sizes } = Theme::current();
    let count = Signal::new(0u32);

    let button = Button::new(
        Size {
            width: 80.0,
            height: 80.0,
        },
        Default::default(),
    )
    .label(Text::new("Click", sizes.font, colors.primary_text))
    .on_click({
        let count = count.clone();
        move || count.update(|n| *n += 1)
    });

    let counter = Text::bind(sizes.font_large, colors.text, move || {
        format!("Clicked {} times", count.get())
    });
    let name = Signal::new(String::new());
    let input = TextInput::new(
        Size {
            width: 240.0,
            height: sizes.control_height,
        },
        Default::default(),
        name.clone(),
    )
    .on_submit(|text| println!("submitted: {text}"));
    let greeting = Text::bind(18.0, colors.text, move || format!("Hello, {}!", name.get()));
    let items = (1..=30).fold(Flex::column().gap(sizes.gap / 2.0), |column, n| {
        column.child(Text::themed(&format!("Item {n}")))
    });
    Flex::column()
        .padding(sizes.padding)
        .gap(sizes.gap)
        .child(Panel {
            size: Size { width: 240.0, height: 60.0 },
            color: Color::rgba(1.0, 0.61, 0.8, 1.0),
        })
        .child(input).child(greeting)
        .child(counter)
        .child(
            Text::themed(
                "meow is a declarative, reactive UI framework for Rust. Resize the window and this paragraph rewraps to fit.",
            )
            .wrap(),
        )
                .child(
            Flex::row()
                .gap(sizes.gap)
                .child(Panel {
                    size: Size { width: 40.0, height: 40.0 },
                    color: Color::rgba(0.8, 0.65, 1.0, 1.0),
                })
                .slot(
                    Slot::new(
                        Text::themed(
                            "This text sits next to a swatch in a row, and it shrinks and wraps to fit whatever room is left.",
                        )
                        .wrap(),
                    )
                    .shrink(1.0),
                ),
        )
        .child(
            Flex::row()
                .gap(sizes.gap)
                .child(button)
                .slot(
                    Slot::new(Panel {
                        size: Size { width: 80.0, height: 80.0 },
                        color: Color::rgba(0.57, 0.94, 0.65, 1.0),
                    })
                    .grow(1.0),
                )
                .child(Panel {
                    size: Size { width: 80.0, height: 80.0 },
                    color: Color::rgba(1.0, 0.9, 0.48, 1.0),
                }),
        )
        .slot(
            Slot::new(Scroll::new(items).background(colors.surface))
                .grow(1.0),
        )
}

fn main() {
    meow::platform::run("meow", build_ui());
}
