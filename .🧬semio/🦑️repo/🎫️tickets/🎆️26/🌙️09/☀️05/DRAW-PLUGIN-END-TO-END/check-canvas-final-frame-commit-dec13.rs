
extern crate self as semio_framework_job;
extern crate self as semio_framework_async_slots;
extern crate self as semio_renderer_wgpu_contracts;
extern crate self as semio_renderer_wgpu_scene_state;
extern crate self as semio_ui_wgpu_hosting;
extern crate self as semio_ui_retained_tree;

use acceptance::*;
use canvas::{commit_prepared_canvas_frame, CanvasFrameCommitError, CanvasMountedFrameEffects, CanvasMountedPayload};
use element_contracts::ScenePointerTarget;
use registry::*;
use scene_slots::{SceneFrameEffects, SceneFrameOutput, SceneFrameOutputBatch, ScenePaintCursor, ScenePaintStep, SceneSlot};
use std::cell::{Cell, RefCell};

pub fn boxed_fixed_slots<T,const N: usize>(make: impl FnMut() -> T) -> Box<[T; N]> {
    let mut make = make;
    Box::new(std::array::from_fn(|_| make()))
}

#[derive(Clone, Copy, Default)]
pub struct RetainedCloneGrant {
    pub maximum_items: usize,
    pub maximum_copy_bytes: usize,
    pub maximum_capacity_bytes: usize,
    pub maximum_release_bytes: usize,
    pub maximum_depth: usize,
}
#[derive(Clone, Copy, Default)]
pub struct RetainedCloneProgress {
    pub copied_items: usize,
    pub released_bytes: usize,
    pub copied_bytes: usize,
}
pub struct FrameworkWidgetContext<'a>(&'a mut ());

#[derive(Clone, Copy, Debug, Default)]
pub struct Viewport { x: f32, y: f32, zoom: f32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceKind { Canvas2d }

pub mod tree {
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum NodeKey { Explicit(String), Positional(u32,u32) }
}

mod element_contracts {
    use super::*;
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct ScenePointerTarget {
        pub host_id: String,
        pub surface_id: String,
        pub window_id: String,
        pub key: tree::NodeKey,
        pub kind: SurfaceKind,
        pub generation: u64,
    }
    impl ScenePointerTarget {
        pub fn same_component_host(&self, other: &Self) -> bool { self == other }
    }
}

#[derive(Default)]
struct SceneSurfaceState {
    mount_owner: Option<ScenePointerTarget>,
    canvas_camera_owner: Option<ScenePointerTarget>,
    viewport: Viewport,
    canvas_framing_revision: Option<u32>,
    pending_canvas_camera_deadline: Option<f64>,
    drag: Option<u32>,
    canvas_click: Option<u32>,
    pointer_was_down: bool,
    camera_dispatch_controller_id: Option<String>,
}

struct Retirement { host_id: Box<str> }
struct TestCell<T: 'static>(&'static std::thread::LocalKey<RefCell<T>>);
impl<T: 'static> TestCell<T> {
    fn try_with<R>(&self, visit: impl FnOnce(&RefCell<T>) -> R) -> Option<R> {
        self.0.try_with(visit).ok()
    }
}
thread_local! {
    static REGISTRY: RefCell<AdmittedSurfaceMap<SceneSurfaceState>> = Default::default();
    static RETIREMENT: RefCell<Option<Retirement>> = Default::default();
}
static SCENE_STATE: TestCell<AdmittedSurfaceMap<SceneSurfaceState>> = TestCell(&REGISTRY);
static SCENE_SURFACE_RETIREMENT: TestCell<Option<Retirement>> = TestCell(&RETIREMENT);

fn owner(host: &str) -> ScenePointerTarget {
    ScenePointerTarget { host_id: host.into(), surface_id: "surface".into(), window_id: "window".into(), key: tree::NodeKey::Explicit("node".into()), kind: SurfaceKind::Canvas2d, generation: 1 }
}
fn viewport(x: f32) -> Viewport { Viewport { x, y: 1.0, zoom: 2.0 } }

fn new_mount(id: &str) -> CanvasSceneUpdate {
    let owner = owner(id);
    let base = observe_canvas_scene(&owner, viewport(1.0)).unwrap().unwrap();
    let mount = CanvasNewMountOwners { key: id.into(), mount: Some(owner.clone()), camera: Some(owner.clone()) };
    CanvasSceneUpdate { owner, base, viewport: viewport(9.0), revision: Some(5),
        controller: Some("canvas-camera".into()), new_mount: Some(mount), retired_controller: None }
}

struct Payload(Option<CanvasSceneUpdate>);
impl CanvasMountedPayload for Payload {
    fn acceptance_update(&self) -> Option<&CanvasSceneUpdate> { self.0.as_ref() }
    fn acceptance_update_mut(&mut self) -> Option<&mut CanvasSceneUpdate> { self.0.as_mut() }
    fn matches_slot(&self, _: &SceneSlot<'_>) -> bool { true }
    fn paint_step(&mut self, _: &SceneSlot<'_>, _: &mut ScenePaintCursor, _: &mut FrameworkWidgetContext<'_>,
        _: RetainedCloneGrant, _: &mut RetainedCloneProgress) -> ScenePaintStep { ScenePaintStep::Complete }
    fn next_prepare_demand(&self) -> RetainedCloneGrant { Default::default() }
    fn prepare_step(&mut self, _: RetainedCloneGrant) -> (Result<bool, ()>, RetainedCloneProgress) {
        (Ok(true), Default::default())
    }
    fn next_close_demand(&self) -> RetainedCloneGrant { Default::default() }
    fn close_step(&mut self, _: RetainedCloneGrant) -> (bool, RetainedCloneProgress) {
        self.0 = None;
        (true, Default::default())
    }
}
struct OtherPayload;
impl SceneFrameEffects for OtherPayload {
    fn next_close_demand(&self) -> RetainedCloneGrant { Default::default() }
    fn close_step(&mut self, _: RetainedCloneGrant) -> (bool, RetainedCloneProgress) { (true, Default::default()) }
}
const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096,
    maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 4 };

fn add_doc(batch: &mut SceneFrameOutputBatch, updates: impl IntoIterator<Item=Option<CanvasSceneUpdate>>) {
    let mut effects = CanvasMountedFrameEffects::new();
    for update in updates { assert!(effects.push(Box::new(Payload(update))).is_ok()); }
    let mut output = SceneFrameOutput::default();
    assert!(output.install(Box::new(effects)).is_ok());
    while !matches!(output.prepare_step(GRANT).0, Ok(true)) {}
    assert!(output.seal());
    assert!(batch.push_prepared(&mut output));
}

fn finish(batch: &mut SceneFrameOutputBatch) {
    for _ in 0..512 {
        if batch.is_empty() { return; }
        assert!(batch.close_step(GRANT).is_some());
    }
    panic!("retained frame effects did not close");
}

#[test]
fn guarded_document_batches_follow_surface_acceptance() {
    for &(name, count, duplicate, missing, stale, busy, gpu, outcome, called) in CASES {
        REGISTRY.with(|cell| *cell.borrow_mut() = Default::default());
        let mut batch = SceneFrameOutputBatch::default();
        for offset in 0..count.div_ceil(2) {
            let first = offset * 2;
            add_doc(&mut batch, (first..(first+2).min(count)).map(|n| {
                (!missing || n != 1).then(|| new_mount(&format!("scene-{}", if duplicate { 0 } else { n })))
            }));
        }
        if stale { REGISTRY.with(|cell| assert!(cell.borrow_mut().try_insert("scene-1".into(), Default::default()).is_ok())); }
        let did_call = Cell::new(false);
        let mut commit = || commit_prepared_canvas_frame(&mut batch, 25.0, || {
            did_call.set(true);
            if gpu { Ok(()) } else { Err("surface denied") }
        });
        let result = if busy { REGISTRY.with(|cell| { let _borrow = cell.borrow_mut(); commit() }) } else { commit() };
        let observed = match result {
            Ok(()) => "accepted",
            Err(CanvasFrameCommitError::Pending) => "pending",
            Err(CanvasFrameCommitError::Superseded) => "stale",
            Err(CanvasFrameCommitError::Surface(_)) => "surface",
            Err(CanvasFrameCommitError::Refused(CanvasSceneAdmission::Capacity)) => "capacity",
            Err(CanvasFrameCommitError::Refused(_)) => "invalid",
        };
        assert_eq!((observed, did_call.get()), (outcome, called), "{name}");
        REGISTRY.with(|cell| {
            let current = cell.borrow();
            if observed == "accepted" {
                assert_eq!(current.len(),count);
                for n in 0..count {
                    let state = current.get(&format!("scene-{n}")).unwrap();
                    assert_eq!((state.viewport.x, state.canvas_framing_revision), (9.0, Some(5)));
                    assert_eq!(state.pending_canvas_camera_deadline, Some(145.0));
                }
            } else {
                assert_eq!(current.len(), usize::from(stale));
                assert!(current.iter().all(|(_,state)| state.pending_canvas_camera_deadline.is_none()));
            }
        });
        finish(&mut batch);
    }
}

#[test]
fn foreign_sealed_payload_prevents_any_platform_call() {
    let mut batch = SceneFrameOutputBatch::default();
    let mut foreign = SceneFrameOutput::default();
    assert!(foreign.install(Box::new(OtherPayload)).is_ok());
    assert!(foreign.seal() && batch.push_prepared(&mut foreign));
    let result=commit_prepared_canvas_frame::<()>(&mut batch, 0.0, || panic!("foreign effect reached surface"));
    assert!(matches!(result,Err(CanvasFrameCommitError::Refused(CanvasSceneAdmission::Invalid))));
    finish(&mut batch);
}

#[test]
fn a_refused_surface_keeps_the_old_controller_for_a_later_commit() {
    let mut current = SceneFrameOutputBatch::default();
    add_doc(&mut current,[Some(new_mount("existing"))]);
    commit_prepared_canvas_frame(&mut current, 0.0, || Ok::<(), ()>(())).unwrap();
    finish(&mut current);

    let owner = owner("existing");
    let base = observe_canvas_scene(&owner, viewport(0.0)).unwrap().unwrap();
    let mut update = CanvasSceneUpdate { owner, base, controller: Some("next".into()), viewport: viewport(12.0),
        revision: Some(6), new_mount: None, retired_controller: None };
    {
        let mut updates=CanvasSceneUpdates::default();
        updates.push(&mut update).unwrap();
        assert_eq!(accept_canvas_scene_frame(&mut updates, 40.0, || Err(7)),
            CanvasSceneAcceptance::Surface(7));
    }
    assert!(update.retired_controller.is_none());
    {
        let mut updates=CanvasSceneUpdates::default();
        updates.push(&mut update).unwrap();
        assert_eq!(accept_canvas_scene_frame(&mut updates, 50.0, || Ok::<(), ()>(())),
            CanvasSceneAcceptance::Accepted);
    }
    assert_eq!(update.retired_controller.as_deref(), Some("canvas-camera"));
    REGISTRY.with(|cell| assert_eq!(cell.borrow().get("existing").unwrap().pending_canvas_camera_deadline, Some(170.0)));
}

struct CountingAllocator;
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;
thread_local! {
    static RELEASE: Cell<Option<usize>> = const { Cell::new(None) };
}
unsafe impl std::alloc::GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        unsafe { std::alloc::System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        let _ = RELEASE.try_with(|bytes| {
            if let Some(total) = bytes.get() { bytes.set(Some(total + layout.size())); }
        });
        unsafe { std::alloc::System.dealloc(ptr, layout) }
    }
}

#[test]
fn cancellation_releases_every_owned_scene_text_under_its_quote() {
    let mut scene = new_mount("cancelling");
    scene.retired_controller = Some(String::with_capacity(400));
    let refused = scene.close_step(RetainedCloneGrant::default());
    assert!(refused.is_none());
    assert_eq!(scene.retired_controller.as_ref().unwrap().capacity(), 400);

    let mut released = 0;
    for _ in 0..32 {
        let Some(quote) = scene.next_close_demand() else { break };
        RELEASE.with(|cell| cell.set(Some(0)));
        let step = scene.close_step(quote).expect("exact grant advances");
        let observed = RELEASE.with(|cell| cell.replace(None)).unwrap();
        assert_eq!(step.copied_items, 1);
        assert_eq!(step.released_bytes, observed);
        assert_eq!(step.released_bytes, quote.maximum_release_bytes);
        released += observed;
    }
    assert!(released > 400);
    assert!(scene.next_close_demand().is_none());
}
