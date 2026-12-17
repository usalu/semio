extern crate self as semio_framework_job;

use effects::{SceneFrameEffects, SceneFrameOutput};
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

#[derive(Clone, Copy, Default)]
pub struct RetainedCloneGrant {
    pub maximum_items: usize,
    pub maximum_copy_bytes: usize,
    pub maximum_capacity_bytes: usize,
    pub maximum_release_bytes: usize,
    pub maximum_depth: usize,
}

#[derive(Default)]
pub struct RetainedCloneProgress {
    pub released_bytes: usize,
}

struct Effect {
    owned: Arc<AtomicUsize>,
}

impl SceneFrameEffects for Effect {
    fn next_prepare_demand(&self) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32, maximum_depth: 1, ..Default::default() }
    }

    fn next_close_demand(&self) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: 8, maximum_depth: 1, ..Default::default() }
    }

    fn close_step(&mut self, grant: RetainedCloneGrant) -> (bool, RetainedCloneProgress) {
        assert!(grant.maximum_items >= 1 && grant.maximum_release_bytes >= 8 && grant.maximum_depth >= 1);
        let previous = self.owned.fetch_sub(1, Ordering::Relaxed);
        assert!(previous > 0);
        (previous == 1, RetainedCloneProgress { released_bytes: 8 })
    }
}

struct Unrelated;
impl SceneFrameEffects for Unrelated {
    fn next_close_demand(&self) -> RetainedCloneGrant { RetainedCloneGrant::default() }
    fn close_step(&mut self, _: RetainedCloneGrant) -> (bool, RetainedCloneProgress) {
        (true, RetainedCloneProgress::default())
    }
}

fn output() -> (SceneFrameOutput, Arc<AtomicUsize>) {
    let owned = Arc::new(AtomicUsize::new(2));
    let mut frame = SceneFrameOutput::default();
    assert!(frame.install(Box::new(Effect { owned: owned.clone() })).is_ok());
    (frame, owned)
}

#[test]
fn language_neutral_lifecycle_agrees_with_owned_frame_output() {
    let mut owners = std::collections::BTreeMap::from([("ready", output()), ("cancelled", output())]);
    for &(key, action, expected, remaining) in SCENARIO {
        let (frame, count) = owners.get_mut(key).unwrap();
        let success = match action {
            "edit" => frame.get_mut::<Effect>().is_some(),
            "seal" => frame.seal(),
            "handoff" => frame.take_prepared::<Effect>().is_some_and(|paint| {
                assert!(Arc::ptr_eq(&paint.owned, count));
                assert_eq!(paint.owned.swap(0, Ordering::Relaxed), 2);
                true
            }),
            "underfund" => frame.close_step(RetainedCloneGrant::default()).is_some(),
            "retire" => frame.close_step(frame.next_close_demand()).is_some_and(|progress| progress.released_bytes == 8),
            "release" => {
                let demand = frame.next_close_demand();
                assert_eq!(demand.maximum_release_bytes, size_of::<Effect>());
                frame.close_step(demand).is_some() && frame.is_empty()
            }
            _ => panic!("unknown fixture action"),
        };
        assert_eq!((success, count.load(Ordering::Relaxed)), (expected, remaining), "{key} {action}");
    }
}

#[test]
fn mismatch_or_second_install_preserve_the_exact_first_payload() {
    let (mut frame, count) = output();
    assert!(frame.install(Box::new(Unrelated)).is_err());
    assert!(frame.take_prepared::<Effect>().is_none());
    let demand = frame.next_prepare_demand();
    assert_eq!(demand.maximum_copy_bytes, 32);
    assert!(!frame.prepare_admitted(RetainedCloneGrant { maximum_copy_bytes: 31, ..demand }));
    assert!(frame.prepare_admitted(demand));
    assert!(frame.seal());
    assert!(frame.take_prepared::<Unrelated>().is_none());
    let payload = frame.take_prepared::<Effect>().unwrap();
    assert!(Arc::ptr_eq(&payload.owned, &count));
    assert!(frame.take_prepared::<Effect>().is_none());
    assert!(frame.install(Box::new(Unrelated)).is_err());
}
