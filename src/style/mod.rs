mod theme;

pub use theme::{Colors, Sizes, Theme};

/// An sRGB color, the same encoding hex codes and color pickers use, scaled to 0..1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Linear-light version, for writing to sRGB render targets.
    pub fn to_linear(self) -> Self {
        let linear = |c: f32| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        Self::rgba(linear(self.r), linear(self.g), linear(self.b), self.a)
    }
}
