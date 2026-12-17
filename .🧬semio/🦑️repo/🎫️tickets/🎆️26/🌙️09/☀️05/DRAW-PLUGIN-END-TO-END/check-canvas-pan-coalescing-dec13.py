"""🧪 Exercise exact staged read-only Canvas panning and its bounded retained motion queue."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
child = generated / "wgpu-canvas-read-only-pan-coalescing-checked-dec13.zip"
assert sha256(child.read_bytes()).hexdigest() == "b06a1bcd09825112592c627d880774df1f2bc360dc6708d9c314071581191409"
with ZipFile(child) as z:
    def source(suffix):
        name, = (name for name in z.namelist() if name.endswith(suffix))
        return z.read(name).decode()
    lowering = source("⌨️scene-input/🦀️.rs")
    commands = source("📋️receipts-drop-and-clipboard/🦀️.rs")
    intents = source("🎬️scene-intents-and-clipboard/🦀️.rs")
    interaction = source("🖱️scene-interaction/🦀️.rs")

def between(text, first, last):
    a = text.index(first)
    return text[a:text.index(last, a)]

assert lowering.index("if move_read_only_canvas_pan") < lowering.index("if !inner.contains(x, y)", lowering.index("pub fn canvas_pointer_move_into"))
assert "read_only_pan_origin: read_only_pan.then_some(([x, y], viewport))" in lowering
assert "if !down && button == 0 && active.as_ref().is_some_and(|active| active.read_only_pan_origin.is_some())" in lowering
assert "engine.presented_scene_pan_capture(window_id) == Some((pointer.0, node))" in commands
assert commands.index("window_id, &scene.host_id, node, kind, rect, motion") < commands.index("host_id: scene.host_id.clone(), driver_drag")
assert "(!read_only_canvas_pan || x.is_finite() && y.is_finite())" in interaction

cases = json.loads((ticket / "canvas-read-only-pan-camera-cases-dec13.json").read_text())
with sqlite3.connect(":memory:") as db:
    for position, origin, previous, applied, current, same_rect, point, expected in cases:
        stable = same_rect and applied == current
        screen = position if stable else previous
        camera = origin if stable else current
        result = db.execute("select ?-(?-?)/max(?,0.01), ?-(?-?)/max(?,0.01), ?",
            (camera[0],point[0],screen[0],camera[2],camera[1],point[1],screen[1],camera[2],current[2])).fetchone()
        assert result == tuple(expected), (result, expected)
    print("SQLite", sqlite3.sqlite_version, "checked", len(cases), "independent camera cases", flush=True)

header=r'''
use std::{alloc::{GlobalAlloc, Layout, System}, cell::{Cell, RefCell}};
#[derive(Clone, Copy, PartialEq, Debug)] struct Rect { x:f32, y:f32, w:f32, h:f32 }
#[derive(Clone, Copy, PartialEq, Debug)] struct Viewport { x:f32, y:f32, zoom:f32 }
type NodeId=u32;
mod ui_render { #[derive(Clone, Copy, PartialEq, Debug)] pub struct PointerId(pub u64); }
mod semio_ui_wgpu_events { #[derive(Clone, Copy)] pub struct EventModifiers; }
mod semio_ui_declaration { pub mod ui {
    #[derive(Clone, Copy, PartialEq)] pub enum SurfaceKind { Canvas2d, TextEditor }
} }
mod semio_ui_wgpu_layout { pub mod chrome { pub type UiDriverDrag = (); } }
mod semio_renderer_wgpu_scene_ink { pub struct InkInteractionJob; }
mod semio_ui_action { #[derive(Debug,PartialEq)] pub enum BoundedActionFault { StringCredits, ItemCredits } }
mod semio_framework_async_slots {
   pub fn boxed_fixed_slots<T,const N:usize>(mut create: impl FnMut()->T)->Box<[T;N]> {Box::new(std::array::from_fn(|_| create()))}
}
'''
header+=r'''
struct ObservingAllocator;
thread_local! { static ALLOCS: Cell<usize> = const { Cell::new(0) }; }
unsafe impl GlobalAlloc for ObservingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _=ALLOCS.try_with(|count|count.set(count.get()+1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) { unsafe {System.dealloc(pointer,layout)} }
}
#[global_allocator] static ALLOCATOR: ObservingAllocator = ObservingAllocator;
use semio_ui_declaration::ui::SurfaceKind;
use semio_ui_wgpu_events::EventModifiers;
use ui_render::PointerId;

const BOUNDS:Rect=Rect{x:0.,y:0.,w:20.,h:20.};
struct CanvasGesture {
    pointer_id: PointerId, document_generation: u64,
    rect:Rect, viewport:Viewport, read_only_pan_origin:Option<([f32;2],Viewport)>, last_x:f32,last_y:f32,
}
struct Gestures(Option<CanvasGesture>);
impl Gestures { fn get_mut(&mut self, id:PointerId)->Option<&mut CanvasGesture> { self.0.as_mut().filter(|gesture|gesture.pointer_id==id) } }
struct Camera {viewport:Viewport,camera_dispatch_controller_id:Option<String>}
struct UiComponentSceneNode {host_id:String,surface_id:String,controller_id:String}
thread_local! {
    static CANVAS_GESTURE:RefCell<Gestures> =const { RefCell::new(Gestures(None)) };
    static CAMERA:RefCell<Camera> =const { RefCell::new(Camera{viewport:Viewport{x:0.,y:0.,zoom:1.},camera_dispatch_controller_id:None}) };
    static COMMITS:Cell<u32> =const { Cell::new(0) };
}
fn canvas_gesture_matches(active:&CanvasGesture, pointer:PointerId, window:&str, host:&str, generation:u64)->bool {
    active.pointer_id==pointer && active.document_generation==generation && window=="editor" && host=="canvas"
}
fn canvas_state_snapshot(_: &str)->(Viewport,bool) { (CAMERA.with_borrow(|state|state.viewport),false) }
fn mutate_scene_state(_: &str, change:impl FnOnce(&mut Camera)) {CAMERA.with_borrow_mut(change)}
fn schedule_scene_camera_dispatch(_: &str, _: &str) { COMMITS.set(COMMITS.get()+1); }
'''
motion = between(lowering, "fn same_canvas_viewport", "pub fn canvas_pointer_move_into")
queue = between(intents, "const SCENE_INTENT_CAPACITY", "    pub fn push_front") + "}\n"
body = r'''
fn pan_motion(x:f32, y:f32) -> SceneIntentEvent {
    SceneIntentEvent::PointerMove{x,y,modifiers:EventModifiers,read_only_canvas_pan:true}
}
fn enqueue(queue:&mut SceneIntentQueue,revision:u64,generation:u64,pointer:u64,bounds:Rect,event:SceneIntentEvent)->Result<(),semio_ui_action::BoundedActionFault> {
    queue.push(revision,generation,Some(PointerId(pointer)),"editor","canvas",1,SurfaceKind::Canvas2d,bounds,event,())
}
fn viewport(value:[f32;3])->Viewport { Viewport{x:value[0],y:value[1],zoom:value[2]} }

#[test]
fn absolute_pan_is_independent_of_sample_count_and_reanchors_on_external_changes() {
    for (screen,origin,previous,last,current,same_rect,point,expected) in CAMERA_CASES {
        let (_,next)=read_only_canvas_pan_step((screen,viewport(origin)),previous,viewport(last),viewport(current),same_rect,point).unwrap();
        assert_eq!(next,viewport(expected));
    }
    let initial=Viewport{x:16_777_216.,y:-16_777_216.,zoom:1.};
    let mut origin=([0.,0.],initial);
    let mut previous=[0.,0.];
    let mut current=initial;
    for sample in 1..=8192 {
        let point=[sample as f32 * (10. / 8192.), sample as f32 * (-12. / 8192.)];
        (origin,current)=read_only_canvas_pan_step(origin,previous,current,current,true,point).unwrap();
        previous=point;
    }
    let (_,one)=read_only_canvas_pan_step(([0.,0.],initial),[0.,0.],initial,initial,true,[10.,-12.]).unwrap();
    assert!(same_canvas_viewport(current,one));
    assert_ne!(one,initial);
    assert!(read_only_canvas_pan_step(([f32::MAX,0.],initial),[f32::MAX,0.],initial,initial,true,[-f32::MAX,0.]).is_none());
}
#[test]
fn captured_motion_continues_outside_and_ignores_invalid_points() {
    let initial=Viewport{x:60.,y:40.,zoom:2.};
    CAMERA.with_borrow_mut(|state|state.viewport=initial);
    CANVAS_GESTURE.with_borrow_mut(|gestures|gestures.0=Some(CanvasGesture{
        pointer_id:PointerId(7),document_generation:4,rect:BOUNDS,viewport:initial,
        read_only_pan_origin:Some(([4.,6.],initial)),last_x:4.,last_y:6.,
    }));
    let scene=UiComponentSceneNode{host_id:"canvas".into(),surface_id:"surface".into(),controller_id:"command".into()};
    assert!(move_read_only_canvas_pan(&scene,BOUNDS,PointerId(7),"editor",4,[74.,-34.]));
    assert_eq!(canvas_state_snapshot("canvas").0,Viewport{x:25.,y:60.,zoom:2.});
    assert!(!move_read_only_canvas_pan(&scene,BOUNDS,PointerId(8),"editor",4,[24.,12.]));
    assert!(move_read_only_canvas_pan(&scene,BOUNDS,PointerId(7),"editor",4,[f32::NAN,-34.]));
    assert_eq!(canvas_state_snapshot("canvas").0,Viewport{x:25.,y:60.,zoom:2.});
    assert_eq!(COMMITS.get(),1);
    let before=ALLOCS.get();
    assert!(move_read_only_canvas_pan(&scene,BOUNDS,PointerId(7),"editor",4,[78.,-32.]));
    let delta=ALLOCS.get()-before;
    assert_eq!(delta,0);
    assert_eq!(COMMITS.get(),2);
}
#[test]
fn captured_burst_uses_one_slot_even_at_a_full_queue() {
    let mut queue=SceneIntentQueue::default();
    queue.head=SCENE_INTENT_CAPACITY-1;
    for _ in 1..SCENE_INTENT_CAPACITY {
        enqueue(&mut queue,11,5,7,BOUNDS,SceneIntentEvent::PointerLeave).unwrap();
    }
    enqueue(&mut queue,11,5,7,BOUNDS,pan_motion(0.,0.)).unwrap();
    let before=ALLOCS.get();
    for sample in 1..=8192 {
        enqueue(&mut queue,11,5,7,BOUNDS,pan_motion(sample as f32,-(sample as f32))).unwrap();
    }
    let delta=ALLOCS.get()-before;
    assert_eq!(delta,0);
    assert_eq!(queue.len,SCENE_INTENT_CAPACITY);
    let release=SceneIntentEvent::PointerUp{x:8192.,y:-8192.,button:0,modifiers:EventModifiers,click_count:1};
    assert_eq!(enqueue(&mut queue,11,5,7,BOUNDS,release),Err(semio_ui_action::BoundedActionFault::ItemCredits));
    for _ in 1..SCENE_INTENT_CAPACITY {
        assert!(matches!(queue.pop_front().unwrap().event,SceneIntentEvent::PointerLeave));
    }
    let last=queue.pop_front().unwrap();
    assert_eq!(last.generation,SCENE_INTENT_CAPACITY as u64);
    assert!(matches!(last.event,SceneIntentEvent::PointerMove{x:8192., y:-8192., read_only_canvas_pan:true,..}));
    enqueue(&mut queue,11,5,7,BOUNDS,release).unwrap();
    assert!(matches!(queue.pop_front().unwrap().event,SceneIntentEvent::PointerUp{button:0,..}));
}
#[test]
fn coalescing_stops_at_releases_ordinary_motion_stale_owner_and_bounds() {
    let mut queue=SceneIntentQueue::default();
    enqueue(&mut queue,11,5,7,BOUNDS,pan_motion(1.,1.)).unwrap();
    let release=SceneIntentEvent::PointerUp{x:2.,y:2.,button:0,modifiers:EventModifiers,click_count:1};
    enqueue(&mut queue,11,5,7,BOUNDS,release).unwrap();
    enqueue(&mut queue,11,5,7,BOUNDS,pan_motion(3.,3.)).unwrap();
    enqueue(&mut queue,11,5,7,BOUNDS,SceneIntentEvent::PointerMove{x:4.,y:4.,read_only_canvas_pan:false,modifiers:EventModifiers}).unwrap();
    enqueue(&mut queue,11,5,7,BOUNDS,pan_motion(5.,5.)).unwrap();
    enqueue(&mut queue,12,5,7,BOUNDS,pan_motion(6.,6.)).unwrap();
    enqueue(&mut queue,12,6,7,BOUNDS,pan_motion(7.,7.)).unwrap();
    enqueue(&mut queue,12,6,9,BOUNDS,pan_motion(8.,8.)).unwrap();
    enqueue(&mut queue,12,6,9,Rect{x:-0.,..BOUNDS},pan_motion(9.,9.)).unwrap();
    queue.slots[8].as_mut().unwrap().retiring=true;
    enqueue(&mut queue,12,6,9,Rect{x:-0.,..BOUNDS},pan_motion(10.,10.)).unwrap();
    assert_eq!(queue.len,10);
    assert!(matches!(queue.pop_front().unwrap().event,SceneIntentEvent::PointerMove{x:1.,..}));
    assert!(matches!(queue.pop_front().unwrap().event,SceneIntentEvent::PointerUp{button:0,..}));
    assert!(matches!(queue.pop_front().unwrap().event,SceneIntentEvent::PointerMove{x:3.,..}));
}
'''
def literal(value):
    if isinstance(value,list): return "["+",".join(map(literal,value))+"]"
    if isinstance(value,bool): return "true" if value else "false"
    return repr(float(value))
constant = "const CAMERA_CASES: [([f32;2],[f32;3],[f32;2],[f32;3],[f32;3],bool,[f32;2],[f32;3]); " + str(len(cases)) + "] = [\n" + ",\n".join("(" + ",".join(map(literal,row)) + ")" for row in cases) + "];\n"
out=generated/"cpb"
out.mkdir(exist_ok=True)
entry=out/"p.rs"
binary=out/"p"
entry.write_text(header+motion+queue+constant+body)
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Awarnings","--test",
                "-C","debuginfo=0",str(entry),"-o",str(binary)],check=True)
subprocess.run([str(binary),"--test-threads=1"],check=True)
