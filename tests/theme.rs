use meow::base::{Rect, Size, Widget};
use meow::render::Painter;
use meow::style::{Color, Theme};
use meow::widgets::{Button, ButtonStyle, InputStyle, Text};

#[derive(Default)]
struct Recorder {
    rects: Vec<(Rect, Color)>,
}

impl Painter for Recorder {
    fn fill_rect(&mut self, rect: Rect, color: Color) {
        self.rects.push((rect, color));
    }
}

#[test]
fn defaults_to_dark() {
    assert_eq!(Theme::current(), Theme::dark());
}

#[test]
fn widgets_read_the_shared_theme_when_built() {
    Theme::set(Theme::light());
    let light = Theme::light().colors;

    assert_eq!(ButtonStyle::default().normal, light.primary);
    assert_eq!(ButtonStyle::default().pressed, light.primary_pressed);
    assert_eq!(InputStyle::default().background, light.input);
    assert_eq!(InputStyle::default().selection, light.selection);

    let button = Button::new(
        Size {
            width: 10.0,
            height: 10.0,
        },
        ButtonStyle::default(),
    );
    let mut recorder = Recorder::default();
    button.paint(Rect::new(0.0, 0.0, 10.0, 10.0), &mut recorder);
    assert_eq!(recorder.rects[0].1, light.primary);

    let text = Text::themed("hi");
    assert!(text.measure(Size::default()).height > 0.0);

    Theme::set(Theme::dark());
    assert_eq!(ButtonStyle::default().normal, Theme::dark().colors.primary);
}
