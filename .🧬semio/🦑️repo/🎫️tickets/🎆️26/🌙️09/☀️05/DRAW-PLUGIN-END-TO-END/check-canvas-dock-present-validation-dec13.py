"""🧪 Exercise guarded presentation geometry with the staged plan and Shell check."""
from hashlib import sha256
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=generated/"wgpu-canvas-dock-present-validation-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="d928af6ede3954bf17f3f30a3c601efc5ac7a725b4ada3f07540f45d1c9b7618"
with ZipFile(source) as archive:
    def read(suffix):
        name,=(n for n in archive.namelist() if n.endswith(suffix))
        return archive.read(name).decode()
    dock=read("⚓️dock/🧬️component/🦀️.rs")
    panel=read("🪀️view-panels/🖱️pointer-input/🦀️.rs")
    commit=read("🖱️scene-interaction/🦀️.rs")
    present=read("🎬️present-step-inner/🦀️.rs")

def between(code,start,end):
    a=code.index(start)
    return code[a:code.index(end,a)]

assert "validate(self, engine, context)" in panel
assert "COMPLETE_GEOMETRY_AUTHORITY: bool = false" in commit
assert "matches_dock_viewport(viewport, &owner.window_id)" in commit
assert present.index("panels.matches_dock_canvas_viewport") < present.index("commit_prepared_canvas_frame(outputs")
assert present.index("panels.current_dock_canvas_bounds(theme)") < present.index("panels.acknowledge_presented_input_after_checked")
entry=between(dock,"    pub fn current_dock_plan_entry","    /// 🔄 Reuses an unchanged private view")
geometry=between(panel,"    pub fn matches_dock_canvas_viewport","    #[cfg(any(test, feature")
payload=between(commit,"    fn matches_primary_document_rect(&self, viewport:", "    fn acceptance_update(")

cases=[
    (0,0,0,0,0,0,0,0,True), (1,0,0,0,0,0,0,0,False),
    (0,1,0,0,0,0,0,0,False), (0,0,1,0,0,0,0,0,False),
    (0,0,0,1,0,0,0,0,False), (0,0,0,0,1,0,0,0,False),
    (0,0,0,0,0,1,0,0,False), (0,0,0,0,0,0,1,0,False),
    (0,0,0,0,0,0,0,1,False),
]
with sqlite3.connect(":memory:") as db:
    for row in cases:
        result,=db.execute("select not (? or ? or ? or ? or ? or ? or ? or ?)",row[:8]).fetchone()
        assert bool(result)==row[-1]

stub=r'''
mod semio_ui_theme {
    pub mod geometry { #[derive(Clone, Copy, PartialEq)] pub struct Rect { pub x:f32,pub y:f32,pub w:f32,pub h:f32 } }
    #[derive(Clone, Copy, PartialEq)] pub enum Level {Window,Panel}
}
mod semio_ui_declaration { pub mod ui {#[derive(Clone,Copy,PartialEq)] pub enum SurfaceKind {Canvas2d,Table}} }
mod semio_renderer_wgpu_dock {
    use super::*;
    pub const MODE_DOCK_MOBILE_MAX_WIDTH_PX:f32=600.;
    pub fn kind_pane_document_rect(rect:Rect,_:Option<&()>,kind:Option<&SurfaceKind>)->Rect {
        assert!(matches!(kind,Some(SurfaceKind::Canvas2d))); rect
    }
}
mod semio_renderer_wgpu_ui_engine {
    pub mod retained_document_consumer {
        use super::super::*;
        #[derive(Clone,Copy)] pub struct Route {pub publication:[u64;2],pub entry:usize}
        #[derive(Clone,Copy)] pub struct SceneFrameViewport {pub route:Option<Route>,pub rect:Rect,pub level:Level}
        impl SceneFrameViewport {
            pub fn dock_route(self)->Option<Route>{self.route}
            pub fn rect(self)->Rect{self.rect}
            pub fn level(self)->Level{self.level}
        }
    }
}
use semio_renderer_wgpu_ui_engine::retained_document_consumer::{Route,SceneFrameViewport};
use semio_ui_declaration::ui::SurfaceKind;
use semio_ui_theme::{geometry::Rect,Level};
use std::collections::BTreeMap;

const BODY:Rect=Rect{x:0.,y:19.,w:100.,h:70.};
const WINDOW:Rect=Rect{x:0.,y:19.,w:82.,h:34.};
#[derive(Clone,Copy)] struct Identity([u64;2]);impl Identity{fn stamp(self)->[u64;2]{self.0}}
struct Device {mobile:bool,coarse_pointer:bool}
struct Hooks(bool);impl Hooks{fn last_input_was_touch(&self)->bool{self.0}}
struct Dock {
    dock:Device,shell_hooks:Hooks,dock_window_plan:Vec<(String,Rect)>,window_frames:BTreeMap<String,()>,kind:Kind,
}
struct Kind {surface_kind:SurfaceKind}
struct Docs; impl Docs {fn window_document_session(&self,_:&str,_:&())->Option<()>{Some(())}}
struct Chrome {screen_w:f32}
struct PanelsViewCtx {dock:Dock,chrome:Chrome,docs:Docs,plugins:()}
impl Dock {
    fn dock_plan_identity(&self, bounds:Rect)->Option<Identity>{(bounds==BODY).then_some(Identity([1,2]))}
    fn window_kind_of(&self,_:(),_:&str)->Option<&Kind>{Some(&self.kind)}
'''
tail=r'''
struct Painter(bool);
impl Painter{fn matches_overlay_route(&self,value:bool)->bool{self.0==value}}
enum MountedPainter{Private(Painter),Other}
struct Payload{painter:MountedPainter,bounds:Rect}

#[test]
fn stale_or_wrong_dock_documents_fail_closed(){
    for (stamp,body,entry,window,rect,level,coarse,kind,accept) in CASES {
        let dock=Dock {dock:Device{mobile:false,coarse_pointer:false},shell_hooks:Hooks(coarse!=0),
            dock_window_plan:vec![("draw".into(),WINDOW)],window_frames:BTreeMap::new(),
            kind:Kind{surface_kind:if kind==0{SurfaceKind::Canvas2d}else{SurfaceKind::Table}}};
        let panels=PanelsViewCtx{dock,chrome:Chrome{screen_w:900.},docs:Docs,plugins:()};
        let viewport=SceneFrameViewport {route:Some(Route {publication:[1,2+stamp],entry}),level:if level==0{Level::Window}else{Level::Panel},
            rect:Rect{x:if rect==0{0.}else{-0.},..WINDOW}};
        assert_eq!(panels.matches_dock_canvas_viewport(Rect{h:70.+body as f32,..BODY},viewport,if window==0{"draw"}else{"different"}),accept);
        assert!(!panels.matches_dock_canvas_viewport(BODY,SceneFrameViewport{route:None,..viewport},"draw"));
    }
}
#[test]
fn only_full_size_base_payload_can_use_window_route(){
    for overlay in [false,true] {
        let p=Payload{painter:MountedPainter::Private(Painter(overlay)),bounds:WINDOW};
        assert_eq!(p.matches_primary_document_rect(WINDOW),!overlay);
        assert!(!p.matches_primary_document_rect(Rect{x:1.,..WINDOW}));
    }
    assert!(!Payload{painter:MountedPainter::Other,bounds:WINDOW}.matches_primary_document_rect(WINDOW));
}
'''
constant="const CASES:[(u64,u64,usize,u64,u64,u64,u64,u64,bool);"+str(len(cases))+"]=["+",".join("("+",".join(str(x).lower() for x in row)+")" for row in cases)+"];\n"
out=generated/"cdv"
out.mkdir(exist_ok=True)
file=out/"checks.rs"
binary=out/"checks"
file.write_text(stub+entry+"}\nimpl PanelsViewCtx {\n"+geometry+"}\n"+tail+"impl Payload {\n"+payload+"}\n"+constant)
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Awarnings","--test",
                "-C","debuginfo=0",str(file),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
print("SQLite independently checked",len(cases),"geometry authority cases")
