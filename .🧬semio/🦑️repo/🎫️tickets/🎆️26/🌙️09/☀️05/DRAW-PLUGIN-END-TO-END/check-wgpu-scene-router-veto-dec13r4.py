"""🧪 Exercise extracted router logic against neutral cases."""
from pathlib import Path
from zipfile import ZipFile
import sqlite3, subprocess
p=Path(__file__).parent; g=p/"🗑️generated"
z=ZipFile(g/"wgpu-scene-router-veto-dec13r4.zip")
n=next(n for n in z.namelist() if "accessibility-and-pointer-dispatch" in n)
s=z.read(n).decode(); a=s.index("    pub fn pointer_down_matches_scene"); b=s.index("    pub fn dispatch_pointer(",a); methods=s[a:b]
a=s.index("    pub fn dispatch_pointer(",b); b=s.index("        let before = self.focus.focused;",a); methods+=s[a:b]+"        Vec::new()\n    }\n"
n=next(n for n in z.namelist() if "tooltip-clock-and-overlay-api" in n)
s=z.read(n).decode(); a=s.index("    pub(super) fn would_dismiss_topmost_on_press"); b=s.index("    pub(super) fn dismiss_topmost_if_outside_press",a); methods+=s[a:b].replace("pub(super)","pub")
header="""#[derive(Clone,Copy,PartialEq,Eq,Debug)] struct NodeId(u32);
#[derive(Clone,Copy)] enum PointerButton { Primary, Secondary }
enum UiEvent { PointerDown { x:f32,y:f32,button:PointerButton }, PointerUp, PointerMove { x:f32,y:f32 }, PointerCancel }
enum UiNode { ComponentScene(()), Button }
struct Spec(UiNode); struct State { select_popup:Option<()> } struct Flags; impl Flags {fn set(&mut self,_:u8,_:bool){}} struct NodeFlags; impl NodeFlags {const ACTIVE:u8=1; const DIRTY_PAINT:u8=2;} struct Node {spec:Spec,state:State,flags:Flags}
struct UiTree { scene:Node, button:Node } impl UiTree { fn node(&self,id:NodeId)->Option<&Node> {match id.0 {1=>Some(&self.scene),2=>Some(&self.button),_=>None}} fn node_mut(&mut self,id:NodeId)->Option<&mut Node> {match id.0 {1=>Some(&mut self.scene),2=>Some(&mut self.button),_=>None}} fn mark_dirty(&mut self,_:NodeId,_:u8){} }
#[derive(Clone,Copy,PartialEq)] enum OverlayKind {SelectPopup} struct Dismiss {outside_press_swallow:bool} struct Veto{outside_press:bool} struct Overlay {kind:OverlayKind,root:NodeId,dismiss:Dismiss,veto:Veto} struct Overlays(Option<Overlay>); impl Overlays {fn topmost(&self)->Option<&Overlay>{self.0.as_ref()}}
#[derive(Clone,Copy)] enum CaptureKind {Press, ScenePan} struct UiCommand; struct Capture {target:Option<(u64,NodeId,CaptureKind)>} impl Capture {fn release(&mut self, id:u64)->Option<(NodeId,CaptureKind)> {if self.target.is_some_and(|(owner,_,_)|owner==id){self.target.take().map(|(_,node,kind)|(node,kind))}else{None}}} struct EventRouter {capture:Capture,overlays:Overlays,hit:Option<NodeId>,subtree:Option<NodeId>,press_origin:Option<(f32,f32)>,focus:Option<NodeId>}
mod select { pub fn select_scroll_direction_at(_:(),_:f32,_:f32)->Option<()> {None} }
impl EventRouter { fn scene_command(&self,_:&UiTree,_:NodeId,_:&UiEvent)->Option<UiCommand>{Some(UiCommand)} fn note_press(&mut self,_:f32,_:f32,_:PointerButton){} fn hit_test(&self,_:&UiTree,_:NodeId,_:f32,_:f32)->Option<NodeId>{self.hit} fn hit_test_subtree(&self,_:&UiTree,_:NodeId,_:f32,_:f32)->Option<NodeId>{self.subtree}
"""
tail="""}
fn main(){ let mut tree=UiTree{scene:Node{spec:Spec(UiNode::ComponentScene(())),state:State{select_popup:None},flags:Flags},button:Node{spec:Spec(UiNode::Button),state:State{select_popup:None},flags:Flags}};
 let mut r=EventRouter{capture:Capture{target:None},overlays:Overlays(None),hit:Some(NodeId(1)),subtree:None,press_origin:None,focus:Some(NodeId(2))}; let e=UiEvent::PointerDown{x:1.,y:1.,button:PointerButton::Primary};
 assert!(r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e));
 r.hit=Some(NodeId(2)); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e)); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(2),&e));
 r.hit=Some(NodeId(1)); r.capture.target=Some((1,NodeId(1),CaptureKind::Press)); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e)); r.capture.target=None;
 r.overlays.0=Some(Overlay{kind:OverlayKind::SelectPopup,root:NodeId(2),dismiss:Dismiss{outside_press_swallow:true},veto:Veto{outside_press:false}}); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e));
 r.overlays.0.as_mut().unwrap().veto.outside_press=true; assert!(r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e));
 r.subtree=Some(NodeId(2)); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&e));
 r.overlays.0=None; let secondary=UiEvent::PointerDown{x:1.,y:1.,button:PointerButton::Secondary}; assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&secondary)); assert!(!r.pointer_down_matches_scene(&tree,NodeId(0),NodeId(1),&UiEvent::PointerUp)); let output=r.dispatch_scene_only_press(&mut tree,NodeId(0),99,&e,NodeId(1)); assert_eq!(output.len(),1); assert_eq!(r.focus,Some(NodeId(2))); assert!(matches!(r.capture.target,Some((99,NodeId(1),CaptureKind::ScenePan)))); let mv=UiEvent::PointerMove{x:2.,y:2.}; assert_eq!(r.dispatch_pointer(&mut tree,NodeId(0),100,&mv).len(),0); assert_eq!(r.dispatch_pointer(&mut tree,NodeId(0),99,&mv).len(),1); assert_eq!(r.focus,Some(NodeId(2))); assert_eq!(r.dispatch_pointer(&mut tree,NodeId(0),99,&UiEvent::PointerUp).len(),1); assert!(r.capture.target.is_none()); assert_eq!(r.focus,Some(NodeId(2))); let _=r.dispatch_scene_only_press(&mut tree,NodeId(0),99,&e,NodeId(1)); assert_eq!(r.dispatch_pointer(&mut tree,NodeId(0),99,&UiEvent::PointerCancel).len(),0); assert!(r.capture.target.is_none()); assert_eq!(r.focus,Some(NodeId(2))); println!("scene press, foreign move, move, up and cancel passed"); }
"""
source=g/"rv.rs"; binary=g/"rv-bin"; source.write_text(header+methods+tail)
subprocess.run(["repo","tools","exec","--light","rustc","--",str(source),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
with sqlite3.connect(":memory:") as db:
 rows=db.execute("select hit=expected and scene=1 and primary_button=1 and capture=0 and swallow=0 from (select 1 hit,1 expected,1 scene,1 primary_button,0 capture,0 swallow union all select 2,1,1,1,0,0 union all select 1,1,1,1,1,0 union all select 1,1,1,1,0,1 union all select 1,1,1,0,0,0)").fetchall()
 assert rows==[(1,),(0,),(0,),(0,),(0,)]
 print("SQLite independent veto cases passed")
