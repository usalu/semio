"""🧪 Exercise planned route freshness and sealed viewport transfer."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = generated / "wgpu-mounted-canvas-document-route-candidate-dec13.zip"
assert sha256(source.read_bytes()).hexdigest() == "6fb0ad8cb1520f9db04d3706cb6f0e7eba6a8d0616e9a02767f7325e0f89c226"

def read(archive, suffix):
    entry, = (name for name in archive.namelist() if name.endswith(suffix))
    return archive.read(entry).decode()

with ZipFile(source) as archive:
    manifest = json.loads(archive.read("stage.json"))
    for name,digest in manifest["outputs"].items():
        assert sha256(archive.read("tree/"+name)).hexdigest()==digest
    viewport = read(archive, "🎁️frame-output/🦀️.rs")
    frame = read(archive, "🖥️frame-into-step-and-frame/🦀️.rs")
    unrouted = read(archive, "⚙️engine/🎞️frame-step/🦀️.rs")
    consumer = read(archive, "📄️retained-document-consumer/🦀️.rs")
    guard = read(archive, "🖱️scene-interaction/🦀️.rs")

assert frame.count("retained_document_frame_is_fresh(window, frame, viewport, owner, document_route)") == 2
assert "viewport.with_route(document_route)" in frame
assert "seal_for_paint(painted_viewport, capture)" in frame
assert "if !fresh || matches!(frame.phase, RetainedPaintPhase::Fault) { target.next_retained_append_cancel_demand(token)" in frame
assert "if !fresh {\n            if let Some(frame)" in frame
assert "frame.document_route.is_some()" in unrouted
assert consumer.count("frame_into_routed_step(") == 3
assert "const COMPLETE_GEOMETRY_AUTHORITY: bool = false;" in guard
assert "if !matches_document_viewport(viewport, &owner.window_id)" in guard

a = frame.index("fn retained_document_frame_is_fresh(")
predicate = frame[a:frame.index("fn append_admitted(", a)]
header = r"""
mod semio_ui_theme {
    #[derive(Debug,Clone,Copy,PartialEq,Eq)]
    pub enum Level { Window, Panel, Other }
    pub mod geometry {
        #[derive(Debug,Clone,Copy,PartialEq)]
        pub struct Rect { pub x:f32,pub y:f32,pub w:f32,pub h:f32 }
    }
}
mod semio_framework_job {
    #[derive(Debug,Clone,Copy,Default)]
    pub struct RetainedCloneGrant {
        pub maximum_items:usize, pub maximum_copy_bytes:usize, pub maximum_capacity_bytes:usize,
        pub maximum_release_bytes:usize, pub maximum_depth:usize
    }
    #[derive(Debug,Clone,Copy,Default)]
    pub struct RetainedCloneProgress {
        pub copied_items:usize, pub copied_bytes:usize, pub released_bytes:usize
    }
}
mod semio_framework_value {
    use super::semio_framework_job;
    pub type ValueError = ();
    pub struct RetainedAllocationEffect<'a>(pub &'a semio_framework_job::RetainedCloneGrant);
    impl RetainedAllocationEffect<'_> {
        pub fn grant(&self)->semio_framework_job::RetainedCloneGrant{*self.0}
        pub fn performed(&mut self, _:usize)->Result<bool,ValueError>{Ok(true)}
    }
}
"""
fixtures = r"""
struct Tree(Option<u64>);
impl Tree { fn layout_publication_witness(&self)->Option<u64>{self.0} }
struct UiWindow {
    revision:u64, theme_revision:u64, viewport_revision:u64, viewport:(f32,f32),
    presented_interaction_epoch:u64, tree:Tree
}
struct RetainedPaintFrame {
    owner:Level, document_route:Option<SceneDocumentRoute>, revision:u64, theme_revision:u64,
    viewport_revision:u64, viewport_origin:[f32;2], interaction_epoch:u64, layout_witness:u64
}
struct Effect;
impl SceneFrameEffects for Effect {
    fn next_close_demand(&self)->RetainedCloneGrant{Default::default()}
    fn close_step(&mut self,_:RetainedCloneGrant)->(bool,RetainedCloneProgress){(true,Default::default())}
}
const BOUNDS:Rect = Rect{x:4.,y:19.,w:100.,h:70.};
fn desktop(publication:[u64;2],anchor:u8)->SceneDocumentRoute {
    SceneDocumentRoute::Panel(PanelDocumentRoute{publication,entry:PanelDocumentEntry::Desktop{anchor}})
}
fn mobile(publication:[u64;2])->SceneDocumentRoute {
    SceneDocumentRoute::Panel(PanelDocumentRoute{publication,entry:PanelDocumentEntry::Mobile})
}
fn dock(publication:[u64;2],entry:usize)->SceneDocumentRoute {
    SceneDocumentRoute::Dock(DockDocumentRoute{publication,entry})
}
#[test]
fn route_admission_checks_surface_and_presentable_publication() {
    assert!(SceneFrameViewport::from_paint(BOUNDS,Level::Panel).unwrap().with_route(Some(dock([1,2],3))).is_none());
    assert!(SceneFrameViewport::from_paint(BOUNDS,Level::Window).unwrap().with_route(Some(desktop([1,2],3))).is_none());
    assert!(SceneFrameViewport::from_paint(BOUNDS,Level::Panel).unwrap().with_route(Some(mobile([0,0]))).is_none());
    let viewport=SceneFrameViewport::from_paint(BOUNDS,Level::Panel).unwrap().with_route(Some(mobile([1,2]))).unwrap();
    assert_eq!(viewport.panel_route().unwrap().entry,PanelDocumentEntry::Mobile);
    assert!(viewport.dock_route().is_none());
    let viewport=SceneFrameViewport::from_paint(BOUNDS,Level::Window).unwrap().with_route(Some(dock([1,2],3))).unwrap();
    assert_eq!(viewport.dock_route().unwrap().entry,3);
    assert!(viewport.panel_route().is_none());
}
#[test]
fn exact_route_is_part_of_retained_frame_freshness() {
    let mut window=UiWindow{revision:3,theme_revision:4,viewport_revision:5,viewport:(100.,70.),presented_interaction_epoch:6,tree:Tree(Some(7))};
    let route=Some(desktop([11,13],2));
    let frame=RetainedPaintFrame{owner:Level::Panel,document_route:route,revision:3,theme_revision:4,
        viewport_revision:5,viewport_origin:[4.,19.],interaction_epoch:6,layout_witness:7};
    assert!(retained_document_frame_is_fresh(&window,&frame,BOUNDS,Level::Panel,route));
    for changed in [None,Some(desktop([12,13],2)),Some(desktop([11,14],2)),Some(desktop([11,13],3)),Some(mobile([11,13])),Some(dock([11,13],2))] {
        assert!(!retained_document_frame_is_fresh(&window,&frame,BOUNDS,Level::Panel,changed));
    }
    assert!(!retained_document_frame_is_fresh(&window,&frame,Rect{x:5.,..BOUNDS},Level::Panel,route));
    assert!(!retained_document_frame_is_fresh(&window,&frame,Rect{h:71.,..BOUNDS},Level::Panel,route));
    window.tree.0=None;
    assert!(!retained_document_frame_is_fresh(&window,&frame,BOUNDS,Level::Panel,route));
}
#[test]
fn sealed_batch_reborrows_the_original_paid_route() {
    let mut document=SceneFrameOutput::default();
    assert!(document.install(Box::new(Effect)).is_ok());
    let quote=SceneFrameOutput::viewport_capture_demand();
    let viewport=SceneFrameViewport::from_paint(BOUNDS,Level::Panel).unwrap().with_route(Some(desktop([11,13],2))).unwrap();
    let short=RetainedCloneGrant{maximum_copy_bytes:quote.maximum_copy_bytes-1,..quote};
    assert!(document.seal_for_paint(viewport,short).is_none());
    assert!(!document.is_sealed());
    let progress=document.seal_for_paint(viewport,quote).unwrap();
    assert_eq!(progress.copied_bytes,std::mem::size_of::<Option<SceneFrameViewport>>());
    assert_eq!(progress.copied_items,1);
    let mut batch=SceneFrameOutputBatch::default();
    assert!(batch.push_prepared(&mut document));
    assert!(document.is_empty());
    assert_eq!(batch.painted_documents_mut::<Effect>().unwrap().next().unwrap().unwrap().0,viewport);
    assert!(batch.take_prepared::<Effect>(0).is_some());
}
"""

out = generated / "cdr"
out.mkdir(exist_ok=True)
entry = out / "check.rs"
entry.write_text(header + viewport[viewport.index("use semio_framework_job"):]+predicate+fixtures)
binary = out / "check"
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Awarnings","--test",
                "-C","debuginfo=0",str(entry),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
with sqlite3.connect(":memory:") as db:
    route_cases = [
        ("window","dock",1,2,1), ("panel","dock",1,2,0), ("window","desktop",1,2,0),
        ("panel","mobile",0,0,0), ("panel","mobile",1,2,1), ("panel","desktop",1,2,1),
        ("other","none",0,0,1),
    ]
    for level,route,hi,lo,allowed in route_cases:
        result=db.execute("""select case
          when ?1='none' then 1 when ?1='dock' then ?2='window'
          else ?2='panel' and (?3<>0 or ?4<>0) end""",[route,level,hi,lo]).fetchone()[0]
        assert result==allowed
print("SQLite independently checked seven route admissions")
