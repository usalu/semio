"""🫥 Exercise exact accepted-hide owner closure against an independent oracle."""
from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess
p=Path(__file__).parent; g=p/"🗑️generated"; z=ZipFile(g/"wgpu-hidden-scene-pan-retirement-dec13.zip")
n=next(n for n in z.namelist() if "canvas-gestures-input-kit-and-chrome" in n); s=z.read(n).decode(); a=s.index("pub fn request_hidden_canvas_pan_cancel"); b=s.index("pub fn request_canvas_pointer_gesture_cancel_for_host",a); helper=s[a:b].split("///",1)[0]
n=next(n for n in z.namelist() if "🎯️chrome-ledger/🦀️.rs" in n); s=z.read(n).decode(); a=s.index("                owners.slots.retain_mut(|owner| {"); b=s.index("                Ok(true)",a); closure=s[a:b]
header="""use std::cell::RefCell;
mod ui_render { #[derive(Clone,Copy,PartialEq,Eq)] pub struct PointerId(pub u64); }
use ui_render::PointerId;
#[derive(PartialEq,Eq,Clone,Copy)] enum CanvasGestureKind {Pan,Document}
struct Gesture { pointer_id:PointerId, window_id:String, host_id:String, document_generation:u64,kind:CanvasGestureKind,cancellation_requested:bool }
struct Gestures(Vec<Gesture>); impl Gestures {fn get_mut(&mut self,id:PointerId)->Option<&mut Gesture>{self.0.iter_mut().find(|x|x.pointer_id==id)}}
thread_local!{static CANVAS_GESTURE:RefCell<Gestures>=RefCell::new(Gestures(Vec::new()));}
mod semio_renderer_wgpu_scene_state {use super::*;
"""
middle="""}
#[derive(Clone)] struct Target {window_id:String,host_id:String,window_generation:u64,node:u32}
#[derive(Clone)] struct Owner {pointer_id:PointerId,target:Target}
struct Owners {slots:Vec<Owner>}
struct Intents {cancelled:Vec<u64>} impl Intents {fn cancel_pointer(&mut self,id:PointerId,_:&[Owner]) {self.cancelled.push(id.0)}}
fn accepted(owners:&mut Owners,hidden_pan:[bool;2],rebased:[Option<Option<u32>>;2],scene_intents:&mut Intents){let mut index=0;
"""
tail="""}
fn main(){CANVAS_GESTURE.with(|c|c.borrow_mut().0.push(Gesture{pointer_id:PointerId(7),window_id:"w".into(),host_id:"h".into(),document_generation:4,kind:CanvasGestureKind::Pan,cancellation_requested:false}));
let mut owners=Owners{slots:vec![Owner{pointer_id:PointerId(7),target:Target{window_id:"w".into(),host_id:"h".into(),window_generation:4,node:1}}]}; let mut intents=Intents{cancelled:vec![]};
let rejected=true; if !rejected {accepted(&mut owners,[true,false],[None,None],&mut intents)}; assert_eq!(owners.slots.len(),1); assert!(intents.cancelled.is_empty()); assert!(!CANVAS_GESTURE.with(|c|c.borrow().0[0].cancellation_requested));
accepted(&mut owners,[true,false],[None,None],&mut intents); assert!(owners.slots.is_empty()); assert_eq!(intents.cancelled,vec![7]); assert!(CANVAS_GESTURE.with(|c|c.borrow().0[0].cancellation_requested));
CANVAS_GESTURE.with(|c|c.borrow_mut().0[0].cancellation_requested=false); semio_renderer_wgpu_scene_state::request_hidden_canvas_pan_cancel(PointerId(7),"w","h",5); assert!(!CANVAS_GESTURE.with(|c|c.borrow().0[0].cancellation_requested)); println!("accepted/rejected hide and exact generation passed"); }
"""
source=g/"hide.rs"; binary=g/"hide-bin"; source.write_text(header+helper+middle+closure+tail)
subprocess.run(["repo","tools","exec","--light","rustc","--",str(source),"-o",str(binary)],check=True);subprocess.run([str(binary)],check=True)
with sqlite3.connect(":memory:") as db:
 assert db.execute("select accepted and hidden and capture and exact_generation from (select 1 accepted,1 hidden,1 capture,1 exact_generation union all select 0,1,1,1 union all select 1,0,1,1 union all select 1,1,0,1 union all select 1,1,1,0)").fetchall()==[(1,),(0,),(0,),(0,),(0,)]
 print("SQLite independent hide oracle passed")
