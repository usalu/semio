from pathlib import Path
import json, sqlite3, subprocess, sys
root=Path(__file__).resolve().parent
path=Path.cwd()/"✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️reconstruction-session/🏃️run-job/🦀️.rs"
source=path.read_text();start=source.index("            if self.selected_owners_transferred && matches!(self.phase, RunPhase::Settled(None))",source.index("impl InteractiveJob for ReconstructionRunJob"));end=source.index("\n        })?;",start);hunk=source[start:end]
start=source.index("    fn next_close_copy_byte_demand(&self)");end=source.index("\n    fn next_close_capacity_byte_demand",start);demand=source[start:end]
program=r"""
extern crate self as semio_framework_value;
use std::sync::atomic::{AtomicBool,Ordering};
static REFUSE:AtomicBool=AtomicBool::new(false);
#[derive(Clone,Copy,Debug,Default)]pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
#[derive(Debug)]pub struct ValueError{progress:RetainedCloneProgress}
impl ValueError{fn with_retained_progress(mut self,p:RetainedCloneProgress)->Self{self.progress=p;self}}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
pub mod retirement{pub mod arc_custody{pub struct ArcLease<T>(pub Option<T>);impl<T> ArcLease<T>{pub fn new(x:T)->Self{Self(Some(x))}}}pub mod controlled{use super::super::*;pub struct ControlledRetirement<T>(pub T);impl<T> ControlledRetirement<T>{pub fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(7)} pub fn new(value:T)->Result<Self,(ValueError,T)>{if REFUSE.load(Ordering::Relaxed){Err((ValueError{progress:Default::default()},value))}else{Ok(Self(value))}}}}}
#[derive(Default)]struct ToolRunTickWriter{bytes:Vec<u8>}impl ToolRunTickWriter{fn new(_:u64)->Self{Self::default()}}
enum RunPhase{Active,Settled(Option<()>)}
struct RunRemnant{phase:RunPhase,engine:Option<u8>,scene:Option<retirement::arc_custody::ArcLease<u8>>,observations:Vec<u8>,owed:Vec<u8>,reload:Option<u8>,writer:ToolRunTickWriter,base_tracks:Vec<u8>,stream_ids:Vec<u8>,frame_notes:Vec<u8>}
fn run_remnant_move_bytes()->usize{std::mem::size_of::<RunRemnant>()+std::mem::size_of::<retirement::controlled::ControlledRetirement<RunRemnant>>()+std::mem::size_of::<bool>()}
struct Grant{maximum_copy_bytes:usize}struct Effect{work:u8,allowed:bool}impl Effect{fn performed(&mut self,_:u64)->Result<bool,ValueError>{if !self.allowed{return Ok(false)}self.work+=1;Ok(true)}}
struct Demand{copy_bytes:usize}struct Outbox;impl Outbox{fn terminal_is_empty(&self)->bool{true}fn retirement_demands(&self)->Result<Demand,ValueError>{Ok(Demand{copy_bytes:0})}}
fn settled(_:&mut Effect,result:Result<RetainedCloneStep,ValueError>,_:bool)->Result<RetainedCloneStep,ValueError>{result}
struct Job{selected_owners_transferred:bool,outbox:Outbox,phase:RunPhase,engine:Option<u8>,scene:Option<u8>,observations:Vec<u8>,owed:Vec<u8>,reload:Option<u8>,writer:ToolRunTickWriter,identity:u64,base_tracks:Vec<u8>,stream_ids:Vec<u8>,frame_notes:Vec<u8>,remnant:Option<retirement::controlled::ControlledRetirement<RunRemnant>>}
impl Job{DEMAND fn transfer(&mut self,effect:&mut Effect,grant:Grant)->Result<RetainedCloneStep,ValueError>{HUNK}}
fn main(){let mode=std::env::args().nth(1).unwrap();REFUSE.store(mode.ends_with("unsupported"),Ordering::Relaxed);let idle=mode.starts_with("idle-");let mut job=Job{selected_owners_transferred:false,outbox:Outbox,phase:if idle{RunPhase::Settled(None)}else{RunPhase::Active},engine:if idle{None}else{Some(1)},scene:if idle{None}else{Some(2)},observations:vec![],owed:vec![],reload:None,writer:ToolRunTickWriter{bytes:vec![1;19]},identity:1,base_tracks:vec![2;31],stream_ids:vec![3;37],frame_notes:vec![4;41],remnant:None};let before=[job.writer.bytes.as_ptr(),job.base_tracks.as_ptr(),job.stream_ids.as_ptr(),job.frame_notes.as_ptr()];let mut effect=Effect{work:0,allowed:!mode.ends_with("no-work")};let copy=run_remnant_move_bytes();assert_eq!(job.next_close_copy_byte_demand().unwrap(),copy*2);let result=job.transfer(&mut effect,Grant{maximum_copy_bytes:if mode.ends_with("denied"){copy*2-1}else{copy*2}});let(after,location)=if let Some(owner)=job.remnant.as_ref(){let r=&owner.0;([r.writer.bytes.as_ptr(),r.base_tracks.as_ptr(),r.stream_ids.as_ptr(),r.frame_notes.as_ptr()],"remnant")}else{([job.writer.bytes.as_ptr(),job.base_tracks.as_ptr(),job.stream_ids.as_ptr(),job.frame_notes.as_ptr()],"job")};assert_eq!(before,after);assert_eq!(job.selected_owners_transferred,location=="remnant");let (ok,reported)=match result{Ok(RetainedCloneStep::Progress(p))=>(true,p.copied_bytes),Ok(RetainedCloneStep::Complete(_))=>panic!("completed before transfer"),Err(e)=>(false,e.progress.copied_bytes)};let expected=if mode.ends_with("denied")||mode.ends_with("no-work"){0}else if mode.ends_with("unsupported"){copy*2}else{copy};assert_eq!(reported,expected);assert_eq!(effect.work,if mode.ends_with("denied")||mode.ends_with("no-work"){0}else{1});assert_eq!(ok,!mode.ends_with("unsupported"));println!("{}",location);}
""".replace("HUNK",hunk).replace("DEMAND",demand)
out=root/"🗑️generated/28";out.mkdir(parents=True,exist_ok=True);src=out/"run-close-transfer.rs";exe=out/"run-close-transfer";src.write_text(program)
subprocess.run([sys.argv[1],"--edition=2021","--crate-name","run_close_transfer",str(src),"-o",str(exe)],check=True,timeout=12)
fixture=json.loads((root/"🧫️run-close-transfer.json").read_text());db=sqlite3.connect(":memory:")
for case in fixture["cases"]:
    expected=db.execute("select case when ? and not ? then ? else ? end",(case["admit"],case["refuse"],"remnant","job")).fetchone()[0]
    actual=subprocess.check_output([str(exe),case["id"]],text=True).strip();assert actual==expected==case["location"],(case,actual,expected)
print(len(fixture["cases"]),"actual transfer hunk vectors passed")
