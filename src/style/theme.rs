use std::cell::Cell;

use super::Color;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub background: Color,
    pub surface: Color,
    pub text: Color,
    pub primary: Color,
    /// Text drawn on top of `primary`, such as button labels.
    pub primary_text: Color,
    pub primary_hovered: Color,
    pub primary_pressed: Color,
    pub input: Color,
    pub input_focused: Color,
    pub selection: Color,
    pub scrollbar: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    pub font: f32,
    pub font_large: f32,
    pub gap: f32,
    pub padding: f32,
    pub control_height: f32,
    pub input_padding: f32,
    pub caret_width: f32,
    pub scroll_gutter: f32,
    pub scrollbar_width: f32,
    pub scrollbar_inset: f32,
    pub scrollbar_min_length: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub colors: Colors,
    pub sizes: Sizes,
}

thread_local! {
    static CURRENT: Cell<Theme> = const { Cell::new(Theme::dark()) };
}

impl Theme {
    pub const fn dark() -> Self {
        Self {
            colors: Colors {
                background: Color::rgba(0.08, 0.08, 0.1, 1.0),
                surface: Color::rgba(0.17, 0.17, 0.23, 1.0),
                text: Color::rgba(1.0, 1.0, 1.0, 1.0),
                primary: Color::rgba(0.53, 0.73, 1.0, 1.0),
                primary_text: Color::rgba(0.08, 0.08, 0.1, 1.0),
                primary_hovered: Color::rgba(0.65, 0.81, 1.0, 1.0),
                primary_pressed: Color::rgba(0.38, 0.57, 0.87, 1.0),
                input: Color::rgba(0.2, 0.2, 0.27, 1.0),
                input_focused: Color::rgba(0.25, 0.29, 0.45, 1.0),
                selection: Color::rgba(0.3, 0.5, 1.0, 0.65),
                scrollbar: Color::rgba(1.0, 1.0, 1.0, 0.5),
            },
            sizes: Sizes {
                font: 16.0,
                font_large: 24.0,
                gap: 12.0,
                padding: 16.0,
                control_height: 36.0,
                input_padding: 8.0,
                caret_width: 2.0,
                scroll_gutter: 10.0,
                scrollbar_width: 4.0,
                scrollbar_inset: 3.0,
                scrollbar_min_length: 24.0,
            },
        }
    }

    pub const fn light() -> Self {
        let dark = Self::dark();
        Self {
            colors: Colors {
                background: Color::rgba(0.96, 0.96, 0.98, 1.0),
                surface: Color::rgba(0.84, 0.84, 0.89, 1.0),
                text: Color::rgba(0.04, 0.04, 0.06, 1.0),
                primary: Color::rgba(0.38, 0.61, 0.94, 1.0),
                primary_text: Color::rgba(0.08, 0.08, 0.1, 1.0),
                primary_hovered: Color::rgba(0.48, 0.69, 0.97, 1.0),
                primary_pressed: Color::rgba(0.29, 0.51, 0.81, 1.0),
                input: Color::rgba(1.0, 1.0, 1.0, 1.0),
                input_focused: Color::rgba(0.82, 0.88, 1.0, 1.0),
                selection: Color::rgba(0.3, 0.5, 1.0, 0.5),
                scrollbar: Color::rgba(0.0, 0.0, 0.0, 0.55),
            },
            sizes: dark.sizes,
        }
    }

    /// The theme every widget built on this thread reads its defaults from.
    pub fn current() -> Self {
        CURRENT.with(|current| current.get())
    }

    /// Replaces the shared theme. Widgets read it when they are constructed,
    /// so call this before building the UI. The window background is read on
    /// every frame.
    pub fn set(theme: Theme) {
        CURRENT.with(|current| current.set(theme));
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}
