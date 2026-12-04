//! 🚦️ Law: a frame loop builds and submits nothing while idle, exactly once per revision bump, and every pending frame.

use super::frame_gate::{FrameGate, RevisionCache};
use std::convert::Infallible;

#[derive(Default)]
struct Loop {
    gate: FrameGate,
    scenes: RevisionCache<u64>,
    builds: u32,
    submits: u32,
}

impl Loop {
    fn frame(&mut self, pending: bool) -> bool {
        let Self { gate, scenes, builds, submits } = self;
        gate.frame::<Infallible>(pending, |revision| {
            scenes.get_or_build(revision, || {
                *builds += 1;
                revision
            });
            *submits += 1;
            Ok(true)
        })
        .unwrap_or_else(|never| match never {})
    }
}

#[test]
fn the_first_frame_renders_and_every_idle_frame_after_it_does_nothing() {
    let mut frames = Loop::default();
    assert!(frames.frame(false));
    for _ in 0..100 {
        assert!(!frames.frame(false));
    }
    assert_eq!((frames.builds, frames.submits), (1, 1));
}

#[test]
fn a_revision_bump_renders_exactly_once() {
    let mut frames = Loop::default();
    frames.frame(false);
    frames.gate.invalidate();
    frames.gate.invalidate();
    assert!(frames.frame(false));
    assert!(!frames.frame(false));
    assert_eq!((frames.builds, frames.submits), (2, 2));
}

#[test]
fn pending_work_renders_every_frame_and_stops_when_it_settles() {
    let mut frames = Loop::default();
    frames.frame(false);
    for _ in 0..3 {
        assert!(frames.frame(true));
    }
    assert!(!frames.frame(false));
    assert_eq!((frames.builds, frames.submits), (4, 4));
}

#[test]
fn a_deferred_frame_stays_dirty_until_presented() {
    let mut gate = FrameGate::default();
    let mut submits = 0;
    assert!(!gate.frame::<Infallible>(false, |_| { submits += 1; Ok(false) }).unwrap_or(false));
    assert!(gate.frame::<Infallible>(false, |_| { submits += 1; Ok(true) }).unwrap_or(false));
    assert!(!gate.frame::<Infallible>(false, |_| { submits += 1; Ok(true) }).unwrap_or(false));
    assert_eq!(submits, 2);
}

#[test]
fn a_failed_frame_stays_dirty() {
    let mut gate = FrameGate::default();
    assert_eq!(gate.frame(false, |_| Err::<bool, &str>("lost")), Err("lost"));
    assert_eq!(gate.frame::<&str>(false, |_| Ok(true)), Ok(true));
    assert!(gate.is_idle(false));
}

#[test]
fn the_cache_rebuilds_only_on_a_new_revision() {
    let mut cache = RevisionCache::default();
    let mut builds = 0;
    for revision in [1, 1, 1, 2, 2] {
        cache.get_or_build(revision, || { builds += 1; revision });
    }
    assert_eq!(builds, 2);
    cache.clear();
    cache.get_or_build(2, || { builds += 1; 2 });
    assert_eq!(builds, 3);
}
