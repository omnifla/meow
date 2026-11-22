use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

thread_local! {
    static DIRTY: Cell<bool> = const { Cell::new(false) };
}

fn mark_dirty() {
    DIRTY.with(|dirty| dirty.set(true));
}

pub fn take_dirty() -> bool {
    DIRTY.with(|dirty| dirty.replace(false))
}

thread_local! {
    static WAKE: Cell<Option<Duration>> = const { Cell::new(None) };
}

pub fn request_wake(after: Duration) {
    WAKE.with(|wake| {
        let next = match wake.get() {
            Some(current) => current.min(after),
            None => after,
        };
        wake.set(Some(next));
    });
}

pub fn take_wake() -> Option<Duration> {
    WAKE.with(|wake| wake.take())
}

type Scope = Vec<(Rc<Cell<u64>>, u64)>;

thread_local! {
    static SCOPES: RefCell<Vec<Scope>> = const { RefCell::new(Vec::new()) };
    static REVISION: Cell<u64> = const { Cell::new(0) };
}

pub fn revision() -> u64 {
    REVISION.with(|revision| revision.get())
}

fn touch(version: &Cell<u64>) {
    version.set(version.get() + 1);
    REVISION.with(|revision| revision.set(revision.get() + 1));
    mark_dirty();
}

fn record(version: &Rc<Cell<u64>>) {
    SCOPES.with(|scopes| {
        if let Some(scope) = scopes.borrow_mut().last_mut() {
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
    SCOPES.with(|scopes| scopes.borrow_mut().push(Vec::new()));
    let result = run();
    let deps = SCOPES.with(|scopes| scopes.borrow_mut().pop().unwrap_or_default());
    (result, Deps(deps))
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
