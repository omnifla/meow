use std::cell::Cell;
use std::rc::Rc;

use meow::base::{Rect, Size, Widget};
use meow::reactive::Signal;
use meow::render::Painter;
use meow::style::Color;
use meow::widgets::Flex;

struct Null;

impl Painter for Null {
    fn fill_rect(&mut self, _rect: Rect, _color: Color) {}
}

struct Counting {
    calls: Rc<Cell<u32>>,
}

impl Widget for Counting {
    fn measure(&self, _available: Size) -> Size {
        self.calls.set(self.calls.get() + 1);
        Size {
            width: 10.0,
            height: 10.0,
        }
    }

    fn paint(&self, _bounds: Rect, _painter: &mut dyn Painter) {}
}

#[test]
fn layout_is_cached_until_a_signal_changes() {
    let calls = Rc::new(Cell::new(0));
    let flex = Flex::column().child(Counting {
        calls: Rc::clone(&calls),
    });
    let bounds = Rect::new(0.0, 0.0, 100.0, 100.0);

    flex.paint(bounds, &mut Null);
    let first = calls.get();
    assert!(first > 0);

    flex.paint(bounds, &mut Null);
    assert_eq!(calls.get(), first);

    Signal::new(0).set(1);
    flex.paint(bounds, &mut Null);
    assert!(calls.get() > first);
}
