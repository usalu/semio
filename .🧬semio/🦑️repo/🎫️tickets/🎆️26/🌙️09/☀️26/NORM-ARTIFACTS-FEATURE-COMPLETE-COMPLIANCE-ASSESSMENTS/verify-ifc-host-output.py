"""📤 Compile and exercise the real IFC host output stage against host interface stubs."""
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
source = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*/✏️editor/📤️ifc-output/🦀️.rs"))
out = ticket / "🗑️generated/ifc-host-output"
out.mkdir(parents=True, exist_ok=True)
probe = out / "probe.rs"
witness_source = out / "ifc-output.rs"
witness_source.write_text(source.read_text().replace("#[derive(semio_framework_value::RetireOwned)]", ""))
probe.write_text(r'''
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_plugin;
extern crate self as semio_s_artifact_norm_iso16757_checks_common;
extern crate self as semio_s_artifact_norm_iso16757_model;
pub struct Iso16757Snapshot;
pub mod store { pub mod os_store { pub mod snapshot_read { pub struct SnapshotRead<T>(pub std::marker::PhantomData<T>); } } }
pub mod ifc_source { pub struct IfcSnapshotSource; impl IfcSnapshotSource { pub fn authority_matches(&self, _: &crate::store::os_store::snapshot_read::SnapshotRead<crate::Iso16757Snapshot>, g: u64, r: [u8;32]) -> bool { g == 7 && r == [3;32] } } }
#[derive(Clone, Copy, Default)] pub struct RetirementDemand { pub copy_bytes: usize, pub capacity_bytes: usize, pub depth: usize }
#[derive(Default)] pub struct Progress { pub copied_items: usize, pub copied_bytes: usize, pub retained_capacity_bytes: usize }
pub mod retained_clone { pub use crate::Progress as RetainedCloneProgress; }
pub enum ValueRefusalKind { InvariantViolated, InvalidValue, AllocationFailed }
#[derive(Debug)] pub struct ValueError; impl ValueError { pub fn literal(_: ValueRefusalKind, _: &'static str) -> Self { Self } }
#[derive(Debug)] pub struct OriginalTurnFailure; impl From<ValueError> for OriginalTurnFailure { fn from(_: ValueError) -> Self { Self } }
pub trait ErasedSnapshotRetirement {}
pub struct OriginalRetirementPoll;
pub struct RetainedAllocationEffect<'a>(pub std::marker::PhantomData<&'a ()>);
pub mod retirement { pub mod controlled {
 pub struct ControlledRetirement<T>(pub Option<T>);
 impl<T> ControlledRetirement<T> {
  pub fn new(value:T)->Result<Self,(crate::ValueError,T)>{Ok(Self(Some(value)))}
  pub fn original_mut(&mut self)->Option<&mut T>{self.0.as_mut()}
  pub fn next_computational_work(&self,_:usize)->Result<u64,crate::ValueError>{Ok(1)}
  pub fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{Ok(Default::default())}
  pub fn step(&mut self,_:usize,_:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.0.take();crate::OriginalRetirementPoll}
  pub fn terminal_is_empty(&self)->bool{self.0.is_none()}
 }
 impl<T> crate::ErasedSnapshotRetirement for ControlledRetirement<T>{}
} }
pub struct Grant { pub maximum_copy_bytes: usize }
pub struct StepContext<'a> { pub funded: bool, pub cancelled: bool, pub spent: usize, pub marker: std::marker::PhantomData<&'a ()> }
impl StepContext<'_> {
 pub fn retained_grant(&self) -> Grant { Grant { maximum_copy_bytes: 2 } }
 pub fn is_cancelled(&self) -> bool { self.cancelled }
 pub fn should_yield(&self) -> bool { false }
 pub fn original_source_parent(&self) -> Result<(), OriginalTurnFailure> { Ok(()) }
 pub fn retained_work_can_enter(&self, _: RetirementDemand) -> bool { self.funded }
 pub fn consume_retained(&mut self, _: Progress) -> Result<(), ValueError> { self.spent += 1; Ok(()) }
 pub fn consume_fuel(&mut self, _: u64) {}
}
pub mod part_libraries { pub mod part_5 {
 pub struct IfcOutputCursor { pub records: Vec<String>, pub record: usize, pub offset: usize }
 impl IfcOutputCursor {
  pub fn into_records(self) -> Result<Vec<String>, Self> { if self.record == 0 && self.offset == 0 { Ok(self.records) } else { Err(self) } }
  pub fn is_complete(&self) -> bool { self.record == self.records.len() }
  pub fn peek(&self, maximum: usize) -> Option<&[u8]> { if self.is_complete() || maximum == 0 { None } else { let r=self.records[self.record].as_bytes(); Some(&r[self.offset..(self.offset + maximum).min(r.len())]) } }
  pub fn consume(&mut self, n: usize) -> bool { if n == 0 || self.is_complete() || n > self.records[self.record].len()-self.offset { return false } self.offset += n; if self.offset==self.records[self.record].len(){self.record+=1;self.offset=0} true }
 }
} }
pub mod app {
 use crate::*;
 pub struct ArtifactOutputChunks { pub bytes: std::cell::RefCell<Vec<u8>>, pub sealed: std::cell::Cell<bool> }
 impl ArtifactOutputChunks {
  pub const MAXIMUM_TOTAL_BYTES: usize = 64;
  pub const CHUNK_BYTES: usize = 4;
  pub fn original_birth_admit(_: usize, target: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> { if !cx.funded{return Ok(false)} *target=Some(Self{bytes:Default::default(),sealed:Default::default()});cx.spent+=1;Ok(true) }
  pub fn push_original(&self, page: &mut Option<Vec<u8>>, _: Option<&()>, cx: &mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> { if !cx.funded{return Ok(false)} let p=page.take().unwrap(); assert!(!p.is_empty() && p.len()<=Self::CHUNK_BYTES);self.bytes.borrow_mut().extend(p);cx.spent+=1;Ok(true) }
  pub fn seal_original(&self, cx: &mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> { if !cx.funded{return Ok(false)} self.sealed.set(true);cx.spent+=1;Ok(true) }
 }
 pub struct ArtifactDownloadOutput { pub filename: String, pub mime_type: String, pub encoding: Option<String>, pub chunks: ArtifactOutputChunks }
 impl ArtifactDownloadOutput { pub fn new(filename:String,mime_type:String,encoding:Option<String>,chunks:ArtifactOutputChunks)->Result<Self,OriginalTurnFailure>{assert!(chunks.sealed.get());Ok(Self{filename,mime_type,encoding,chunks})} }
}
''' + f'#[path = {str(witness_source)!r}] mod adapter;\n'.replace("'", '"') + r'''
fn main() {
 use adapter::{IfcOutputHandoff, IfcOutputStep};
 let cursor = || part_libraries::part_5::IfcOutputCursor { records: vec!["abc".to_owned(), "ö123".to_owned()], record:0, offset:0 };
 let mut stale = IfcOutputHandoff::new(cursor()).ok().unwrap();
 let mut cancelled = IfcOutputHandoff::new(cursor()).ok().unwrap();
 let mut handoff = IfcOutputHandoff::new(cursor()).ok().unwrap();
 let source = ifc_source::IfcSnapshotSource;
 let read = store::os_store::snapshot_read::SnapshotRead(std::marker::PhantomData);
 let mut cx = StepContext { funded:false, cancelled:false, spent:0, marker:std::marker::PhantomData };
 assert!(stale.step(&source,&read,8,[3;32],&mut cx).is_err());
 assert!(stale.step(&source,&read,7,[3;32],&mut cx).is_err());
 cx.cancelled=true;
 assert!(cancelled.step(&source,&read,7,[3;32],&mut cx).is_err());
 cx.cancelled=false;
 assert!(cancelled.publish(&source,&read,7,[3;32],&mut cx).is_err());
 assert_eq!(cx.spent,0);
 assert_eq!(handoff.step(&source,&read,7,[3;32],&mut cx).unwrap(), IfcOutputStep::Pending);
 assert!(handoff.publish(&source,&read,7,[3;32],&mut cx).unwrap().is_none());
 cx.funded=true;
 for _ in 0..100 { if handoff.step(&source,&read,7,[3;32],&mut cx).unwrap()==IfcOutputStep::Ready { break } }
 let output=handoff.publish(&source,&read,7,[3;32],&mut cx).unwrap().unwrap();
 assert_eq!(output.filename,"catalogue.ifc");assert_eq!(output.mime_type,"application/x-step");assert!(output.encoding.is_none());
 assert_eq!(&*output.chunks.bytes.borrow(), "abcö123".as_bytes());
 assert!(handoff.publish(&source,&read,7,[3;32],&mut cx).unwrap().is_none());
 let mut advanced=cursor();assert!(advanced.consume(1));assert!(IfcOutputHandoff::new(advanced).is_err());
 for owner in [&mut handoff,&mut stale,&mut cancelled] {
  owner.begin_close();assert!(!owner.terminal_is_empty());
  owner.close_demands(4).ok().unwrap();
  owner.close_step(4,&mut RetainedAllocationEffect(std::marker::PhantomData));
  assert!(owner.terminal_is_empty());
 }
}
''')
compiler = sys.argv[1:] or ["repo", "tools", "exec", "--light", "rustc", "--"]
subprocess.run(compiler + ["--edition", "2024", str(probe), "-o", str(out / "probe")], check=True, cwd=root)
subprocess.run([out / "probe"], check=True, cwd=root)
print("IFC funded output stage preserved bytes, gating, sealing and one-shot publication.")
