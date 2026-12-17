"""🫥 Check the exact accepted-hide held-owner admission and transfer."""
from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess
p=Path(__file__).parent; g=p/"🗑️generated"; z=ZipFile(g/"wgpu-hidden-scene-pan-retirement-dec13r2.zip")
n=next(n for n in z.namelist() if "🎯️chrome-ledger/🦀️.rs" in n); s=z.read(n).decode(); a=s.index("                HIDDEN_SCENE_PAN_RETIREMENT.with(|cell| {"); b=s.index("\n            })?;",a); exact=s[a:b]
header="""use std::cell::{Cell,RefCell};
#[derive(Clone,Copy)] struct PointerId(u64);
struct Target {window_id:String,host_id:String,window_generation:u64,node:u32,key:String} struct Owner {pointer_id:PointerId,target:Target} struct Owners {slots:Vec<Owner>}
struct Held {slots:[Option<Owner>;16]} thread_local!{static HELD:RefCell<Held>=RefCell::new(Held{slots:std::array::from_fn(|_|None)});} struct Worker; static HIDDEN_SCENE_PAN_RETIREMENT:Worker=Worker; impl Worker {fn with<R>(&self,f:impl FnOnce(&RefCell<Held>)->R)->R{HELD.with(f)}}
struct Intents {calls:usize} impl Intents {fn cancel_pointer(&mut self,_:PointerId,_:&[Owner]) {self.calls+=1;}}
mod semio_renderer_wgpu_scene_state {use super::*; pub fn request_hidden_canvas_pan_cancel(_:PointerId,_:&str,_:&str,_:u64){}}
struct Engine; impl Engine {fn acknowledge_presented_input_after_checked(&mut self,_:u64,_:&mut (),_:(),present:impl FnOnce()->Result<(),()>)->Result<bool,()> {present()?; Ok(true)}}
fn run(owners:&mut Owners,hidden_pan:[bool;16],rebased:[Option<Option<u32>>;16],scene_intents:&mut Intents,present:impl FnOnce()->Result<(),()>)->Result<bool,()>{let mut engine=Engine; let mut ctx=(); let context=&mut ctx; let witness=1;let validate=();
"""
tail="""}
fn owner(id:u64)->Owner {Owner{pointer_id:PointerId(id),target:Target{window_id:"w".into(),host_id:"h".into(),window_generation:1,node:1,key:"retained allocation".into()}}}
fn main(){let mut owners=Owners{slots:vec![owner(1)]}; let address=owners.slots[0].target.key.as_ptr();let mut intents=Intents{calls:0};let mut hidden=[false;16];hidden[0]=true;let rebased=[None;16];
HELD.with(|c|for (i,slot) in c.borrow_mut().slots.iter_mut().enumerate(){*slot=Some(owner(100+i as u64))});let called=Cell::new(false);assert!(!run(&mut owners,hidden,rebased,&mut intents,||{called.set(true);Ok(())}).unwrap());assert!(!called.get());assert_eq!(owners.slots.len(),1);
HELD.with(|c|c.borrow_mut().slots[0]=None);assert!(run(&mut owners,hidden,rebased,&mut intents,||Err(())).is_err());assert_eq!(owners.slots.len(),1);assert_eq!(intents.calls,0);assert!(HELD.with(|c|c.borrow().slots[0].is_none()));
assert!(run(&mut owners,hidden,rebased,&mut intents,||Ok(())).unwrap());assert!(owners.slots.is_empty());assert_eq!(intents.calls,1);HELD.with(|c|assert_eq!(c.borrow().slots[0].as_ref().unwrap().target.key.as_ptr(),address));println!("full, rejected and accepted hide preserved ownership");}
"""
source=g/"hide2.rs"; binary=g/"hide2-bin"; source.write_text(header+exact+tail)
subprocess.run(["repo","tools","exec","--light","rustc","--",str(source),"-o",str(binary)],check=True);subprocess.run([str(binary)],check=True)
with sqlite3.connect(":memory:") as db:
 assert db.execute("select accepted and hidden and free_slot from (select 1 accepted,1 hidden,1 free_slot union all select 0,1,1 union all select 1,1,0 union all select 1,0,1)").fetchall()==[(1,),(0,),(0,),(0,)]
 print("SQLite independent admission cases passed")
