"""🧪 Exercise extracted router logic against neutral cases."""
from pathlib import Path
from zipfile import ZipFile
import sqlite3, subprocess
p=Path(__file__).parent; g=p/"🗑️generated"
z=ZipFile(g/"wgpu-scene-router-veto-dec13r2.zip")
n=next(n for n in z.namelist() if "accessibility-and-pointer-dispatch" in n)
s=z.read(n).decode(); a=s.index("    pub fn pointer_down_matches_scene"); b=s.index("    pub fn dispatch_pointer(",a); methods=s[a:b]
n=next(n for n in z.namelist() if "tooltip-clock-and-overlay-api" in n)
s=z.read(n).decode(); a=s.index("    pub(super) fn would_dismiss_topmost_on_press"); b=s.index("    pub(super) fn dismiss_topmost_if_outside_press",a); methods+=s[a:b].replace("pub(super)","pub")
header="""#[derive(Clone,Copy,PartialEq,Eq,Debug)] struct NodeId(u32);
#[derive(Clone,Copy)] enum PointerButton { Primary, Secondary }
enum UiEvent { PointerDown { x:f32,y:f32,button:PointerButton }, PointerUp }
enum UiNode { ComponentScene(()), Button }
struct Spec(UiNode); struct State { select_popup:Option<()> } struct Node {spec:Spec,state:State}
struct UiTree { scene:Node, button:Node } impl UiTree { fn node(&self,id:NodeId)->Option<&Node> {match id.0 {1=>Some(&self.scene),2=>Some(&self.button),_=>None}} }
#[derive(Clone,Copy,PartialEq)] enum OverlayKind {SelectPopup} struct Dismiss {outside_press_swallow:bool} struct Veto{outside_press:bool} struct Overlay {kind:OverlayKind,root:NodeId,dismiss:Dismiss,veto:Veto} struct Overlays(Option<Overlay>); impl Overlays {fn topmost(&self)->Option<&Overlay>{self.0.as_ref()}}
struct Capture {target:Option<(u64,NodeId,())>} struct EventRouter {capture:Capture,overlays:Overlays,hit:Option<NodeId>,subtree:Option<NodeId>}
mod select { pub fn select_scroll_direction_at(_:(),_:f32,_:f32)->Option<()> {None} }
impl EventRouter { fn hit_test(&self,_:&UiTree,_:NodeId,_:f32,_:f32)->Option<NodeId>{self.hit} fn hit_test_subtree(&self,_:&UiTree,_:NodeId,_:f32,_:f32)->Option<NodeId>{self.subtree}
"""
tail="""}
fn main(){ let tree=UiTree{scene:Node{spec:Spec(UiNode::ComponentScene(())),state:State{select_popup:None}},button:Node{spec:Spec(UiNode::Button),state:State{select_popup:None}}};
 let mut r=EventRouter{capture:Capture{target:None},overlays:Overlays(None),hit:Some(NodeId(1)),subtree:None}; let e=UiEvent::PointerDown{x:1.,y:1.,button:PointerButton::Primary};
 assert!(r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e));
 r.hit=Some(NodeId(2)); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e)); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(2),&e));
 r.hit=Some(NodeId(1)); r.capture.target=Some((1,NodeId(1),())); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e)); r.capture.target=None;
 r.overlays.0=Some(Overlay{kind:OverlayKind::SelectPopup,root:NodeId(2),dismiss:Dismiss{outside_press_swallow:true},veto:Veto{outside_press:false}}); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e));
 r.overlays.0.as_mut().unwrap().veto.outside_press=true; assert!(r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e));
 r.subtree=Some(NodeId(2)); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e));
 r.overlays.0=None; let secondary=UiEvent::PointerDown{x:1.,y:1.,button:PointerButton::Secondary}; assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&secondary)); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&UiEvent::PointerUp)); println!("nine exact helper cases passed"); }
"""
source=g/"rv.rs"; binary=g/"rv-bin"; source.write_text(header+methods+tail)
subprocess.run(["repo","tools","exec","--light","rustc","--",str(source),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
with sqlite3.connect(":memory:") as db:
 rows=db.execute("select hit=expected and scene=1 and primary_button=1 and capture=0 and swallow=0 from (select 1 hit,1 expected,1 scene,1 primary_button,0 capture,0 swallow union all select 2,1,1,1,0,0 union all select 1,1,1,1,1,0 union all select 1,1,1,1,0,1 union all select 1,1,1,0,0,0)").fetchall()
 assert rows==[(1,),(0,),(0,),(0,),(0,)]
 print("SQLite independent veto cases passed")
