use std::cell::RefCell;

use crate::base::{Event, Rect, Size, Widget};
use crate::layout::{self, Align, Direction, Fixed, Item, Spec};
use crate::reactive;
use crate::render::Painter;

pub struct Slot {
    widget: Box<dyn Widget>,
    item: Item,
}

impl Slot {
    pub fn new(widget: impl Widget + 'static) -> Self {
        Self {
            widget: Box::new(widget),
            item: Item::default(),
        }
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.item.padding = padding;
        self
    }

    pub fn grow(mut self, grow: f32) -> Self {
        self.item.grow = grow;
        self
    }

    pub fn shrink(mut self, shrink: f32) -> Self {
        self.item.shrink = shrink;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.item.align = align;
        self
    }
}

const CACHE_ENTRIES: usize = 8;

type Key = (Fixed, Size);

#[derive(Default)]
struct Cache {
    revision: u64,
    entries: Vec<(Key, Size, Vec<Rect>)>,
}

pub struct Flex {
    spec: Spec,
    slots: Vec<Slot>,
    cache: RefCell<Cache>,
}

impl Flex {
    pub fn row() -> Self {
        Self::new(Direction::Row)
    }

    pub fn column() -> Self {
        Self::new(Direction::Column)
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.spec.gap = gap;
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.spec.padding = padding;
        self
    }

    pub fn child(self, widget: impl Widget + 'static) -> Self {
        self.slot(Slot::new(widget))
    }

    pub fn slot(mut self, slot: Slot) -> Self {
        self.slots.push(slot);
        self
    }

    fn new(direction: Direction) -> Self {
        Self {
            spec: Spec {
                direction,
                gap: 0.0,
                padding: 0.0,
            },
            slots: Vec::new(),
            cache: RefCell::new(Cache::default()),
        }
    }

    fn solve(&self, fixed: Fixed, limit: Size) -> (Size, Vec<Rect>) {
        let key = (fixed, limit);
        let revision = reactive::revision();
        {
            let mut cache = self.cache.borrow_mut();
            if cache.revision != revision {
                cache.revision = revision;
                cache.entries.clear();
            }
            if let Some((_, size, rects)) = cache.entries.iter().find(|entry| entry.0 == key) {
                return (*size, rects.clone());
            }
        }
        let (size, rects) = self.compute(fixed, limit);
        let mut cache = self.cache.borrow_mut();
        if cache.entries.len() >= CACHE_ENTRIES {
            cache.entries.remove(0);
        }
        cache.entries.push((key, size, rects.clone()));
        (size, rects)
    }

    fn compute(&self, fixed: Fixed, limit: Size) -> (Size, Vec<Rect>) {
        let items: Vec<Item> = self.slots.iter().map(|slot| slot.item).collect();
        layout::solve_measured(self.spec, &items, fixed, limit, &mut |index, room| {
            self.slots[index].widget.measure(room)
        })
    }

    fn child_rects(&self, bounds: Rect) -> Vec<Rect> {
        let fixed = Fixed {
            width: Some(bounds.size.width),
            height: Some(bounds.size.height),
        };
        let (_, mut rects) = self.solve(fixed, bounds.size);
        for rect in &mut rects {
            rect.origin.x += bounds.origin.x;
            rect.origin.y += bounds.origin.y;
        }
        rects
    }
}

impl Widget for Flex {
    fn measure(&self, available: Size) -> Size {
        let natural = self.solve(Fixed::default(), layout::UNBOUNDED).0;
        if natural.width <= available.width {
            return natural;
        }
        let fixed = Fixed {
            width: Some(available.width),
            height: None,
        };
        self.solve(fixed, available).0
    }

    fn paint(&self, bounds: Rect, painter: &mut dyn Painter) {
        for (slot, rect) in self.slots.iter().zip(self.child_rects(bounds)) {
            slot.widget.paint(rect, painter);
        }
    }

    fn event(&mut self, bounds: Rect, event: &Event) -> bool {
        let rects = self.child_rects(bounds);
        let mut changed = false;
        for (slot, rect) in self.slots.iter_mut().zip(rects) {
            changed |= slot.widget.event(rect, event);
        }
        changed
    }
}
