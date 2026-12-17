
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_ui_retained_tree;
extern crate self as semio_ui_declaration;
extern crate self as semio_ui_arena;
extern crate self as ui_contract;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RetainedCloneGrant {
    pub maximum_items: usize,
    pub maximum_copy_bytes: usize,
    pub maximum_capacity_bytes: usize,
    pub maximum_release_bytes: usize,
    pub maximum_depth: usize,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RetainedCloneProgress {
    pub copied_items: usize,
    pub copied_bytes: usize,
    pub retained_capacity_bytes: usize,
    pub released_bytes: usize,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
impl RetainedCloneStep {
    pub fn progress(self) -> RetainedCloneProgress {
        match self { Self::Progress(p) | Self::Complete(p) => p }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ValueRefusalKind { AllocationFailed, DepthLimit, InvariantViolated, OwnershipLimit, UnsupportedOwner, WorkLimit }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ValueError(ValueRefusalKind, &'static str);
impl ValueError {
    pub fn literal(kind: ValueRefusalKind, message: &'static str) -> Self { Self(kind, message) }
}
pub type UiNodeId = u64;
pub type NodeId = u32;
pub mod ui {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum SurfaceKind { Canvas2d }
}
pub mod tree {
    #[derive(Clone, PartialEq, Eq, Debug)]
    pub enum NodeKey { Explicit(String), Positional(u32,u32) }
}
pub mod element_contracts {
    #[derive(Clone)]
    pub struct ScenePointerTarget {
        pub host_id: String,
        pub window_id: String,
        pub surface_id: String,
        pub document_id: u64,
        pub window_generation: u64,
        pub component_generation: u64,
        pub kind: crate::ui::SurfaceKind,
        pub node: u32,
        pub key: crate::tree::NodeKey,
    }
    impl ScenePointerTarget {
        pub fn same_component_host(&self, other: &Self) -> bool {
            self.host_id == other.host_id && self.window_id == other.window_id
                && self.surface_id == other.surface_id && self.document_id == other.document_id
                && self.window_generation == other.window_generation
                && self.component_generation == other.component_generation
                && self.kind == other.kind && self.key == other.key
        }
    }
}

use std::{cell::RefCell, collections::BTreeMap};
use element_contracts::ScenePointerTarget;
use dispatch::{AcceptedCanvasCameraDispatch, CameraDeadlines, dispatch_accepted_canvas_camera_step};

pub struct CanvasSceneUpdate {
    owner: ScenePointerTarget,
    revision: Option<u32>,
    dispatch_pending: bool,
}
type SceneMap = BTreeMap<String, Camera>;
struct Camera { canvas_framing_revision: Option<u32>, canvas_camera_owner: Option<ScenePointerTarget> }
thread_local! {
    static STATES: RefCell<SceneMap> = const { RefCell::new(BTreeMap::new()) };
    static DEADLINES: RefCell<CameraDeadlines> = RefCell::new(Default::default());
}
struct SceneCell<T: 'static>(&'static std::thread::LocalKey<RefCell<T>>);
impl<T> SceneCell<T> {
    fn try_with<R>(&self, f: impl FnOnce(&RefCell<T>) -> R) -> Option<R> { self.0.try_with(f).ok() }
}
static SCENE_CAMERA_DISPATCH_DEADLINES_MS: SceneCell<CameraDeadlines> = SceneCell(&DEADLINES);

mod canvas_frame_acceptance {
    use super::*;
    pub(super) fn try_scene_state<R>(visit: impl FnOnce(&RefCell<SceneMap>) -> R) -> Option<R> { STATES.try_with(visit).ok() }
    pub(super) fn with_retiring_host<R>(visit: impl FnOnce(Option<&str>) -> R) -> Option<R> { Some(visit(None)) }
}

const GRANT: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096,
    maximum_release_bytes: 4096, maximum_depth: 2,
};
struct Directory;
impl Directory {
    fn new() -> Self {
        DEADLINES.with(|cell| cell.borrow_mut().install(GRANT).unwrap());
        Self
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        DEADLINES.with(|cell| {
            let mut store = cell.borrow_mut();
            while !store.terminal_is_empty() { store.close_step(GRANT).unwrap(); }
        });
    }
}
fn target(generation: u64) -> ScenePointerTarget {
    ScenePointerTarget {
        host_id: "host".to_owned(), window_id: "window".to_owned(), surface_id: "surface".to_owned(),
        document_id: 1, window_generation: 2, component_generation: generation,
        kind: ui::SurfaceKind::Canvas2d, node: 4, key: tree::NodeKey::Explicit("canvas".to_owned()),
    }
}

#[test]
fn language_neutral_scheduling_scenarios() {
    for &(name, existing, accepted, current_generation, current_revision, funded, expected, final_deadline) in CASES {
        let directory = Directory::new();
        let owner = target(5);
        let mut candidate = CanvasSceneUpdate { owner: owner.clone(), revision: Some(11), dispatch_pending: true };
        STATES.with(|cell| cell.borrow_mut().insert(owner.host_id.clone(), Camera {
            canvas_camera_owner: Some(target(current_generation)), canvas_framing_revision: Some(current_revision),
        }));
        if existing >= 0.0 {
            DEADLINES.with(|cell| dispatch::queue_scene_camera_deadline(
                &mut cell.borrow_mut(), &owner, &owner.host_id, &owner.surface_id, existing, GRANT,
            ).unwrap());
        }
        let result = dispatch_accepted_canvas_camera_step(&mut candidate, accepted, if funded { GRANT } else { Default::default() });
        let (actual, receipt) = match result {
            Ok((AcceptedCanvasCameraDispatch::Complete, receipt)) => ("complete", receipt),
            Ok((AcceptedCanvasCameraDispatch::Superseded, receipt)) => ("superseded", receipt),
            Ok((AcceptedCanvasCameraDispatch::Pending, receipt)) => ("pending", receipt),
            Err(_) => ("refused", Default::default()),
        };
        assert_eq!(actual, expected, "{name}");
        assert_eq!(candidate.dispatch_pending, expected == "refused");
        let at = DEADLINES.with(|cell| cell.borrow().get(&owner.host_id).map_or(-1.0, |record| record.at_ms));
        assert_eq!(at, final_deadline, "{name}");
        assert_eq!(receipt.copied_items, usize::from(at != existing));
        drop(directory);
    }
}

#[test]
fn borrowed_deadline_retains_intent_and_allows_retry() {
    let _directory = Directory::new();
    let owner = target(5);
    STATES.with(|cell| cell.borrow_mut().insert(owner.host_id.clone(), Camera {
        canvas_camera_owner: Some(owner.clone()), canvas_framing_revision: Some(11),
    }));
    let mut candidate = CanvasSceneUpdate { owner, revision: Some(11), dispatch_pending: true };
    DEADLINES.with(|cell| {
        let _busy = cell.borrow_mut();
        let result = dispatch_accepted_canvas_camera_step(&mut candidate, 1.0, GRANT).unwrap();
        assert_eq!(result, (AcceptedCanvasCameraDispatch::Pending, Default::default()));
        assert!(candidate.dispatch_pending);
    });
    let result = dispatch_accepted_canvas_camera_step(&mut candidate, 1.0, GRANT).unwrap();
    assert_eq!(result.0, AcceptedCanvasCameraDispatch::Complete);
    assert!(!candidate.dispatch_pending);
    assert_eq!(result.1.retained_capacity_bytes, "hostsurfacehostwindowsurfacecanvas".len());
}
