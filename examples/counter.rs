use meow::base::Size;
use meow::reactive::Signal;
use meow::style::Theme;
use meow::widgets::{Button, Flex, Text};

fn main() {
    let theme = Theme::current();
    let count = Signal::new(0u32);

    let button = Button::new(
        Size {
            width: 120.0,
            height: theme.sizes.control_height + 4.0,
        },
        Default::default(),
    )
    .label(Text::new(
        "Add one",
        theme.sizes.font,
        theme.colors.primary_text,
    ))
    .on_click({
        let count = count.clone();
        move || count.update(|n| *n += 1)
    });

    let label = Text::bind(theme.sizes.font_large, theme.colors.text, move || {
        format!("Clicked {} times", count.get())
    });

    meow::platform::run(
        "counter",
        Flex::column()
            .padding(theme.sizes.padding)
            .gap(theme.sizes.gap)
            .child(label)
            .child(button),
    );
}
