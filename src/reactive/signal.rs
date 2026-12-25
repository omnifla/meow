use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

thread_local! {
    static DIRTY: Cell<bool> = const { Cell::new(false) };
}

pub fn take_dirty() -> bool {
    DIRTY.replace(false)
}

thread_local! {
    static WAKE: Cell<Option<Duration>> = const { Cell::new(None) };
}

pub fn request_wake(after: Duration) {
    WAKE.set(Some(WAKE.get().map_or(after, |current| current.min(after))));
}

pub fn take_wake() -> Option<Duration> {
    WAKE.take()
}

thread_local! {
    static SCOPES: RefCell<Vec<Deps>> = const { RefCell::new(Vec::new()) };
    static REVISION: Cell<u64> = const { Cell::new(0) };
}

pub fn revision() -> u64 {
    REVISION.get()
}

fn touch(version: &Cell<u64>) {
    version.set(version.get() + 1);
    REVISION.set(REVISION.get() + 1);
    DIRTY.set(true);
}

fn record(version: &Rc<Cell<u64>>) {
    SCOPES.with_borrow_mut(|scopes| {
        if let Some(Deps(scope)) = scopes.last_mut() {
            if !scope.iter().any(|(seen, _)| Rc::ptr_eq(seen, version)) {
                scope.push((Rc::clone(version), version.get()));
            }
        }
    });
}

#[derive(Default)]
pub struct Deps(Vec<(Rc<Cell<u64>>, u64)>);

impl Deps {
    pub fn is_stale(&self) -> bool {
        self.0.iter().any(|(version, seen)| version.get() != *seen)
    }
}

pub fn track<R>(run: impl FnOnce() -> R) -> (R, Deps) {
    SCOPES.with_borrow_mut(|scopes| scopes.push(Deps::default()));
    let result = run();
    let deps = SCOPES.with_borrow_mut(|scopes| scopes.pop().unwrap_or_default());
    (result, deps)
}

pub struct Signal<T> {
    value: Rc<RefCell<T>>,
    version: Rc<Cell<u64>>,
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self {
            value: Rc::clone(&self.value),
            version: Rc::clone(&self.version),
        }
    }
}

impl<T> Signal<T> {
    pub fn new(value: T) -> Self {
        Self {
            value: Rc::new(RefCell::new(value)),
            version: Rc::new(Cell::new(0)),
        }
    }

    pub fn set(&self, value: T) {
        *self.value.borrow_mut() = value;
        touch(&self.version);
    }

    pub fn update(&self, change: impl FnOnce(&mut T)) {
        change(&mut self.value.borrow_mut());
        touch(&self.version);
    }

    pub fn with<R>(&self, read: impl FnOnce(&T) -> R) -> R {
        record(&self.version);
        read(&self.value.borrow())
    }
}

impl<T: Clone> Signal<T> {
    pub fn get(&self) -> T {
        self.with(|value| value.clone())
    }
}
