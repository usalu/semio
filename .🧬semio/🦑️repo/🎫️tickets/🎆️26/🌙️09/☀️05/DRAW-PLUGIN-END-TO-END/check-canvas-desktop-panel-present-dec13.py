"""🧪 Exercise actual staged desktop panel geometry and presentation matching."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=generated/"wgpu-mounted-canvas-desktop-panel-present-candidate-dec13.zip"
peer=generated/"wgpu-mounted-canvas-desktop-panel-present-candidate-dec13-ports-dependencies-peer.zip"
assert sha256(source.read_bytes()).hexdigest()=="c2e68c9ef653fccd052dec2420351b0d65150389215461a05a895b954591645c"

def read(archive, suffix):
    entry,=(n for n in archive.namelist() if n.endswith(suffix))
    return archive.read(entry).decode()

def function(code, head, indent=""):
    start=code.index(head)
    end=code.index("\n"+indent+"}",start)+len(indent)+2
    return code[start:end]+"\n"

with ZipFile(source) as a, ZipFile(peer) as b:
    manifest=json.loads(a.read("stage.json"))
    for name,digest in manifest["outputs"].items():
        assert sha256(a.read("tree/"+name)).hexdigest()==digest
    peer_manifest=json.loads(b.read("manifest.json"))
    assert not peer_manifest["guardFailures"]
    ports=json.loads((ticket/"canvas-desktop-panel-present-ports-dec13.json").read_text())
    flowed_hash=peer_manifest["effective"][ports[0]]["sha256"]
    model=b.read("peer/"+flowed_hash)
    assert sha256(model).hexdigest()==flowed_hash
    route=read(a,"🎁️frame-output/🦀️.rs")
    chrome=read(a,"🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs")
    layout=read(a,"🍱️view-chrome/🧱️chrome-paint-and-navbar/🦀️.rs")
    dock=read(a,"⚓️dock/🖼️chrome-frame-and-main-window/🦀️.rs")
    panel=read(a,"🪀️view-panels/🖱️pointer-input/🦀️.rs")
    present=read(a,"🎬️present-step-inner/🦀️.rs")
    scene=read(a,"🖱️scene-interaction/🦀️.rs")

assert "cursor.desktop_panel_publication = self.dock.desktop_panels.publication();" in chrome
assert "cursor.desktop_panel_paint.get_or_insert_with(" in chrome
assert "frame_effects, None, cx);" in chrome
assert "frame_effects, route, cx).unwrap_or(false)" in chrome
assert "restart_viewport_after_host_reflow()" in chrome
assert "panels.matches_desktop_panel_canvas_viewport(body, theme, viewport, window_id, engine)" in present
assert present.index("acknowledge_presented_input_after_checked")<present.index("panels.matches_desktop_panel_canvas_viewport")
assert "const COMPLETE_GEOMETRY_AUTHORITY: bool = false;" in scene
assert "owner.kind != semio_ui_declaration::ui::SurfaceKind::Canvas2d" in scene

cases=[
    ("current",""), ("wrong stamp","panels.dock.stamp=Some([11,14]);"),
    ("closed","panels.dock.open[0]=false;"), ("wrong leaf","panels.dock.active=Some(\"other\");"),
    ("removed document","panels.docs.panel_documents.clear();"), ("mobile mode","panels.chrome.0=true;"),
    ("reflow","engine.height=Some(151.);"), ("no accepted root","engine.height=None;"),
    ("body changed","body.x+=1.;"), ("theme changed","theme.gap_standard+=1.;"),
    ("wrong rows","route.entry=PanelDocumentEntry::Desktop{anchor:0,rows:1};"),
    ("wrong anchor","route.entry=PanelDocumentEntry::Desktop{anchor:8,rows:2};"),
    ("mobile route","route.entry=PanelDocumentEntry::Mobile;"),
]
with sqlite3.connect(":memory:") as db:
    geometry=db.execute("""with params as (
      select 0 x,40 y,1000 w,700 h,10 inset,24 bar,40 nav,8 gap,280 width,150 intrinsic,2 rows,2 panels
      ), band as (
      select *, y-(nav+bar)*0.5-inset+bar as top,
                   (h+(nav+bar)*0.5-bar-gap*(panels-1))/panels as cap from params
      )
      select x+inset+gap,top+inset+bar*rows+gap,width-2*gap,
             min(cap,intrinsic+bar*rows+2*gap)-bar*rows-2*gap from band""").fetchone()
    assert geometry == (18,88,264,150)
    scenarios=[]
    for i,(label,change) in enumerate(cases):
        expected=db.execute("select ?=0",[i]).fetchone()[0]
        scenarios.append(f"check(|panels,engine,body,theme,route|{{{change}}},{str(bool(expected)).lower()},{json.dumps(label)});")
numbers=",".join(str(float(value)) for value in geometry)

fixture=r"""
mod semio_ui_theme {
    #[derive(Debug,Clone,Copy,PartialEq,Eq)] pub enum Level {Window,Panel,Other}
    pub mod geometry {
        #[derive(Debug,Clone,Copy,PartialEq)] pub struct Rect{pub x:f32,pub y:f32,pub w:f32,pub h:f32}
        impl Rect {
            pub fn new(x:f32,y:f32,w:f32,h:f32)->Self{Self{x,y,w,h}}
            pub fn inset(self,amount:f32)->Self{Self::new(self.x+amount,self.y+amount,(self.w-2.*amount).max(0.),(self.h-2.*amount).max(0.))}
        }
    }
}
use std::collections::HashMap;
use semio_ui_theme::{geometry::Rect,Level};
struct Theme{panel_inset:f32,gap_standard:f32,navbar_height:f32,control_height:f32}
mod ui_contract {
    #[derive(Clone,Copy)] pub enum FlowBlock {Up,Down}
    impl FlowBlock{pub fn is_reversed(self)->bool{matches!(self,Self::Up)}}
}
struct Flow{block:ui_contract::FlowBlock}
#[derive(Clone,Copy,PartialEq,Eq)] struct PanelAnchor(usize);
impl PanelAnchor {
    const ALL:[Self;8]=[Self(0),Self(1),Self(2),Self(3),Self(4),Self(5),Self(6),Self(7)];
    fn index(self)->usize{self.0}
    fn horizontal(self)->&'static str{["left","middle","right","right","right","middle","left","left"][self.0]}
    fn vertical(self)->&'static str{["top","top","top","middle","bottom","bottom","bottom","middle"][self.0]}
    fn flow(self)->Flow{Flow{block:if self.vertical()=="bottom"{ui_contract::FlowBlock::Up}else{ui_contract::FlowBlock::Down}}}
}
const ANCHOR_COLUMN_ORDER:[PanelAnchor;8]=[
    PanelAnchor(0),PanelAnchor(7),PanelAnchor(6),PanelAnchor(1),PanelAnchor(5),PanelAnchor(2),PanelAnchor(3),PanelAnchor(4)
];
struct AnchorState{size:f32,active:Option<&'static str>}
impl AnchorState{fn active_tab(&self)->Option<&str>{self.active}}
struct Publication(Option<[u64;2]>);
impl Publication{fn publication(&self)->Option<[u64;2]>{self.0}}
pub struct ShellDockState{desktop_panels:Publication,open:[bool;8],state:AnchorState,stamp:Option<[u64;2]>,active:Option<&'static str>}
impl ShellDockState{
    fn anchor_open(&self, anchor:PanelAnchor)->bool{self.open[anchor.0]}
    fn anchor_state(&self,_:PanelAnchor)->&AnchorState{&self.state}
    DOCK
}
fn floating_panel_width(size:f32,body:Rect,_:&Theme)->f32{size.min(body.w)}
pub struct ChromeViewCtx;
impl ChromeViewCtx{ DESKTOP }

pub struct CandidateUi{height:Option<f32>}
impl CandidateUi{fn surface_content_height(&self,_:&str)->Option<f32>{self.height}}
mod semio_renderer_wgpu_ui_engine {
    pub mod retained_document_consumer{pub use crate::{PanelDocumentEntry,SceneFrameViewport};}
}
mod semio_renderer_wgpu_ui_engine_dump {
    pub mod chrome_ledger{pub use crate::CandidateUi;}
}
mod semio_renderer_wgpu_shell_dock {pub use crate::ShellDockState;}
mod semio_renderer_wgpu_shell_view_chrome {pub use crate::ChromeViewCtx;}
struct Chrome(bool);
impl Chrome{fn mobile_panel_active(&self)->bool{self.0}}
struct Docs{panel_documents:HashMap<&'static str,()>}
struct PanelsViewCtx{dock:ShellDockState,chrome:Chrome,docs:Docs}
impl PanelsViewCtx{MATCHER}
fn check(change:impl FnOnce(&mut PanelsViewCtx,&mut CandidateUi,&mut Rect,&mut Theme,&mut PanelDocumentRoute), expected:bool,label:&str){
    let mut panels=PanelsViewCtx{
        dock:ShellDockState{desktop_panels:Publication(Some([11,13])),open:[true,false,false,false,false,false,true,false],
            state:AnchorState{size:280.,active:Some("draw")},stamp:Some([11,13]),active:Some("draw")},
        chrome:Chrome(false),docs:Docs{panel_documents:HashMap::from([("draw",())])}
    };
    let mut engine=CandidateUi{height:Some(150.)};
    let mut body=Rect::new(0.,40.,1000.,700.);
    let mut theme=Theme{panel_inset:10.,gap_standard:8.,navbar_height:40.,control_height:24.};
    let mut route=PanelDocumentRoute{publication:[11,13],entry:PanelDocumentEntry::Desktop{anchor:0,rows:2}};
    change(&mut panels,&mut engine,&mut body,&mut theme,&mut route);
    panels.dock.desktop_panels.0=panels.dock.stamp;
    panels.dock.state.active=panels.dock.active;
    let painted=SceneFrameViewport::from_paint(Rect::new(ORACLE),Level::Panel).unwrap()
        .with_route(Some(SceneDocumentRoute::Panel(route))).unwrap();
    assert_eq!(panels.matches_desktop_panel_canvas_viewport(body,&theme,painted,"draw",&engine),expected,"{label}");
}
#[test]
fn same_lock_route_checks_geometry_and_refuses_current_state_changes(){
    SCENARIOS
}
"""
dock_methods="".join(function(dock,"    "+name,"    ") for name in
    ["fn anchor_tab_height_with_rows(","pub fn anchor_content_height_with_rows(","pub fn anchor_content_rect_with_rows("])
fixture=fixture.replace("DOCK",dock_methods).replace("DESKTOP",function(chrome,"    pub fn desktop_panel_rect(","    ")).replace(
    "MATCHER",function(panel,"    pub fn matches_desktop_panel_canvas_viewport(","    ")).replace("ORACLE",numbers).replace("SCENARIOS","\n    ".join(scenarios))

out=generated/"dpp"
out.mkdir(exist_ok=True)
entry=out/"check.rs"
entry.write_text(route[route.index("/// 🪟 Identifies"):route.index("pub trait SceneFrameEffects")]+
    function(chrome,"pub fn chrome_hosted_panel_overhang(")+function(chrome,"pub fn panel_band(")+
    function(layout,"pub fn anchor_panel_rect(")+function(model.decode(),"pub fn flowed_anchor_content_rect(")+fixture)
binary=out/"check"
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-Awarnings","--test",
                "-C","debuginfo=0",str(entry),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
print(f"Desktop presenter matched independent SQLite geometry and exercised {len(cases)} current-state cases")
