use acceptance::*;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

const SCENE_SURFACE_CAPACITY: usize = 256;
const SCENE_SURFACE_ID_BYTE_CAPACITY: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AdmittedSurfaceToken(u64);
#[derive(Clone, Copy, Debug, Default)]
pub struct Viewport { x: f32, y: f32, zoom: f32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceKind { Canvas2d }

mod element_contracts {
    use super::*;
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct ScenePointerTarget {
        pub host_id: String,
        pub kind: SurfaceKind,
        pub generation: u64,
    }
    impl ScenePointerTarget {
        pub fn same_component_host(&self, other: &Self) -> bool { self == other }
    }
}
use element_contracts::ScenePointerTarget;

#[derive(Default)]
struct SceneSurfaceState {
    mount_owner: Option<ScenePointerTarget>,
    canvas_camera_owner: Option<ScenePointerTarget>,
    viewport: Viewport,
    canvas_framing_revision: Option<u32>,
    drag: Option<u32>,
    canvas_click: Option<u32>,
    pointer_was_down: bool,
    camera_dispatch_controller_id: Option<String>,
}

struct AdmittedSurfaceMap<T> {
    entries: BTreeMap<String, (AdmittedSurfaceToken, T)>,
    epoch: u64,
    external_reservations: usize,
    closing: bool,
}
impl<T> Default for AdmittedSurfaceMap<T> {
    fn default() -> Self {
        Self { entries: BTreeMap::new(), epoch: 0, external_reservations: 0, closing: false }
    }
}
impl<T> AdmittedSurfaceMap<T> {
    fn get(&self, key: &str) -> Option<&T> { self.entries.get(key).map(|row| &row.1) }
    fn get_mut(&mut self, key: &str) -> Option<&mut T> { self.entries.get_mut(key).map(|row| &mut row.1) }
    fn token(&self, key: &str) -> Option<AdmittedSurfaceToken> { self.entries.get(key).map(|row| row.0) }
    fn len(&self) -> usize { self.entries.len() }
    fn try_insert(&mut self, key: String, value: T) -> Result<(), ()> {
        if self.closing || self.entries.contains_key(&key)
            || self.len() + self.external_reservations >= SCENE_SURFACE_CAPACITY
        {
            return Err(());
        }
        self.epoch += 1;
        self.entries.insert(key, (AdmittedSurfaceToken(self.epoch), value));
        Ok(())
    }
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

fn owner(host: &str, generation: u64) -> ScenePointerTarget {
    ScenePointerTarget { host_id: host.into(), kind: SurfaceKind::Canvas2d, generation }
}
fn viewport(x: f32) -> Viewport { Viewport { x, y: 1.0, zoom: 2.0 } }

fn new_mount(id: &str) -> CanvasSceneUpdate {
    let owner = owner(id, 1);
    let base = observe_canvas_scene(&owner, viewport(1.0)).unwrap().unwrap();
    let mount = CanvasNewMountOwners { key: id.into(), mount: Some(owner.clone()), camera: Some(owner.clone()) };
    CanvasSceneUpdate { owner, base, viewport: viewport(9.0), revision: Some(5),
        controller: Some("canvas-camera".into()), new_mount: Some(mount), retired_controller: None, dispatch_pending: false }
}

#[test]
fn the_whole_batch_validates_before_platform_acceptance() {
    for &(name, duplicate, stale, retiring, available, surface, expected, invoked) in CASES {
        REGISTRY.with(|cell| *cell.borrow_mut() = Default::default());
        RETIREMENT.with(|cell| *cell.borrow_mut() = None);
        let mut batch = [new_mount("artboard-a"), new_mount(if duplicate { "artboard-a" } else { "artboard-b" })];
        REGISTRY.with(|cell| {
            assert_eq!(cell.borrow().len(), 0, "{name}");
            let mut registry = cell.borrow_mut();
            if stale {
                registry.try_insert("artboard-b".into(), SceneSurfaceState::default()).unwrap();
            }
            if !available {
                registry.external_reservations = SCENE_SURFACE_CAPACITY - 1;
            }
        });
        if retiring {
            RETIREMENT.with(|cell| *cell.borrow_mut() = Some(Retirement { host_id: "artboard-b".into() }));
        }
        let called = Cell::new(false);
        let result = accept_canvas_scene_frame(&mut batch, || {
            called.set(true);
            if surface { Ok(()) } else { Err("surface denied") }
        });
        let result_name = match result {
            CanvasSceneAcceptance::Pending => "pending",
            CanvasSceneAcceptance::Refused(CanvasSceneAdmission::Stale) => "stale",
            CanvasSceneAcceptance::Refused(CanvasSceneAdmission::Capacity) => "capacity",
            CanvasSceneAcceptance::Refused(CanvasSceneAdmission::Invalid) => "invalid",
            CanvasSceneAcceptance::Surface("surface denied") => "surface",
            CanvasSceneAcceptance::Surface(_) => "unexpected surface error",
            CanvasSceneAcceptance::Accepted => "accepted",
        };
        assert_eq!((result_name, called.get()), (expected, invoked), "{name}");
        REGISTRY.with(|cell| {
            let registry = cell.borrow();
            if expected == "accepted" {
                assert_eq!(registry.len(), 2);
                for scene in &batch {
                    let state = registry.get(&scene.owner.host_id).unwrap();
                    assert_eq!(state.canvas_framing_revision, Some(5));
                    assert_eq!(state.canvas_camera_owner.as_ref(), Some(&scene.owner));
                    assert_eq!(state.viewport.x, 9.0);
                    assert!(scene.dispatch_pending);
                    assert!(scene.controller.is_none());
                }
            } else {
                assert_eq!(registry.len(), usize::from(stale));
                for scene in &batch {
                    assert!(scene.controller.is_some());
                    assert!(scene.new_mount.as_ref().unwrap().camera.is_some());
                }
            }
        });
    }
}

#[test]
fn a_live_camera_change_rejects_the_stale_framing_receipt() {
    REGISTRY.with(|cell| *cell.borrow_mut() = Default::default());
    let mut scene = new_mount("artboard");
    assert_eq!(accept_canvas_scene_frame(std::slice::from_mut(&mut scene), || Ok::<(), ()>(())), CanvasSceneAcceptance::Accepted);
    let base = observe_canvas_scene(&scene.owner, viewport(0.0)).unwrap().unwrap();
    let mut update = CanvasSceneUpdate { owner: scene.owner, base, viewport: viewport(22.0), revision: Some(6),
        controller: Some("next".into()), new_mount: None, retired_controller: None, dispatch_pending: false };
    REGISTRY.with(|cell| cell.borrow_mut().get_mut("artboard").unwrap().viewport = viewport(14.0));
    assert_eq!(accept_canvas_scene_frame(std::slice::from_mut(&mut update), || panic!("stale frame reached the surface")),
               CanvasSceneAcceptance::<()>::Refused(CanvasSceneAdmission::Stale));
    assert_eq!(update.controller.as_deref(), Some("next"));
    let base = observe_canvas_scene(&update.owner, viewport(0.0)).unwrap().unwrap();
    update.base = base;
    assert_eq!(accept_canvas_scene_frame(std::slice::from_mut(&mut update), || Ok::<(), ()>(())), CanvasSceneAcceptance::Accepted);
    assert_eq!(update.retired_controller.as_deref(), Some("canvas-camera"));
    assert!(update.dispatch_pending);
}

#[test]
fn busy_scene_or_retirement_keeps_frame_ownership_private() {
    REGISTRY.with(|cell| *cell.borrow_mut() = Default::default());
    let mut scene = new_mount("artboard");
    REGISTRY.with(|cell| {
        let _held = cell.borrow_mut();
        assert_eq!(accept_canvas_scene_frame(std::slice::from_mut(&mut scene), || panic!("busy frame reached the surface")),
                   CanvasSceneAcceptance::<()>::Pending);
    });
    RETIREMENT.with(|cell| {
        let _held = cell.borrow_mut();
        assert_eq!(accept_canvas_scene_frame(std::slice::from_mut(&mut scene), || panic!("busy frame reached the surface")),
                   CanvasSceneAcceptance::<()>::Pending);
    });
    assert!(scene.controller.is_some());
}
