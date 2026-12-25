use meow::reactive::{revision, take_dirty, track, Signal};

#[test]
fn set_and_get_round_trip() {
    let signal = Signal::new(1);
    signal.set(5);
    assert_eq!(signal.get(), 5);
}

#[test]
fn clones_share_state() {
    let a = Signal::new(0);
    let b = a.clone();
    b.update(|value| *value += 2);
    assert_eq!(a.get(), 2);
}

#[test]
fn writes_mark_dirty_until_taken() {
    let signal = Signal::new(0);
    assert!(!take_dirty());
    signal.set(1);
    assert!(take_dirty());
    assert!(!take_dirty());
}

#[test]
fn tracking_detects_changes_to_signals_that_were_read() {
    let signal = Signal::new(1);
    let (value, deps) = track(|| signal.get());
    assert_eq!(value, 1);
    assert!(!deps.is_stale());
    signal.set(2);
    assert!(deps.is_stale());
}

#[test]
fn tracking_ignores_signals_that_were_not_read() {
    let read = Signal::new(1);
    let other = Signal::new(1);
    let (_, deps) = track(|| read.get());
    other.set(5);
    assert!(!deps.is_stale());
}

#[test]
fn revision_advances_on_every_write() {
    let signal = Signal::new(0);
    let before = revision();
    signal.set(1);
    signal.update(|value| *value += 1);
    assert_eq!(revision(), before + 2);
}
