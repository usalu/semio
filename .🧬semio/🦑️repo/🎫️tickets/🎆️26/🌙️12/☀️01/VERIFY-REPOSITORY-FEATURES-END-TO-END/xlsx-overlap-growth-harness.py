"""🧪 Exercise actual overlap replacement and generic paid growth with shaped effects."""
from pathlib import Path
import ast,shutil,subprocess,tempfile
ticket=Path(__file__).parent
tree=ast.parse((ticket/"audit-xlsx-scratch-funded.py").read_text())
head=(ticket/"audit-xlsx-scratch-funded.py").read_text().split('head=r"""',1)[1].split('"""',1)[0]
head=head[:head.index('#[path = "PATH"] mod growth;')]
head=head.replace("pub fn invariant(_:&str)->Self{Self}", "pub fn invariant(_:&str)->Self{Self} pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}")
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
scratch=next(root.rglob("💾️scratch-growth/🦀️.rs")).resolve()
overlap=next(root.rglob("🗣️vocabulary/📏️overlap/🦀️.rs")).resolve()
law=r'''
extern crate self as semio_s_artifact_stdio_xlsx_base_scratch_growth;
#[path="SCRATCH"] mod scratch;
pub use scratch::{ScratchGrowth,ScratchGrowthFailure,WorksheetScratchFailure};
#[path="OVERLAP"] mod overlap;
use overlap::{ArrayOverlapSweep,OverlapRecordStatus};
use overlap::growth::OverlapGrowth;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:8}}
fn effect<'a>(g:RetainedCloneGrant,w:u64,a:&'a mut Option<usize>)->RetainedAllocationEffect<'a>{RetainedAllocationEffect{grant:g,actual:a,work:0,maximum:w}}
fn grow(s:&mut ArrayOverlapSweep){
 let needed=s.next_storage().unwrap();let mut growth=OverlapGrowth::new(s,needed).unwrap();let mut marker=None;
 let d=growth.demand(s).unwrap();let mut short=grant();short.maximum_capacity_bytes=d.capacity_bytes.saturating_sub(1);
 let mut turn=effect(short,1,&mut marker);assert_eq!(growth.advance(s,&mut turn).work,0);assert_eq!(marker,None);
 let mut turns=0;
 while !growth.is_complete(){
  turns+=1;assert!(turns<10000);let demand=growth.demand(s).unwrap();assert!(demand.depth>0);
  let mut no=effect(grant(),0,&mut marker);assert_eq!(growth.advance(s,&mut no).work,0);
  let mut one=effect(grant(),1,&mut marker);let outcome=growth.advance(s,&mut one);assert_eq!(outcome.work,1);outcome.result.unwrap();marker=None;
 }
}
fn main(){
 let mut s=ArrayOverlapSweep::default();for i in 0..80 {
  let b=[i*2,i%7,i*2,i%7];loop{let(work,status)=s.record_step(b,1);assert!(work<=1);match status {
   OverlapRecordStatus::Progress=>{},OverlapRecordStatus::NeedStorage(_)=>grow(&mut s),OverlapRecordStatus::Inserted=>break,_=>panic!("record"),
  }}
 }
 loop{let(work,status)=s.advance(1);assert!(work<=1);if status==overlap::OverlapStatus::Clear{break}assert_eq!(status,overlap::OverlapStatus::Pending)}
 let mut canceled=ArrayOverlapSweep::default();let b=[1,0,1,0];loop{if let OverlapRecordStatus::NeedStorage(_)=canceled.record_step(b,1).1{break}}
 let mut growth=OverlapGrowth::new(&canceled,canceled.next_storage().unwrap()).unwrap();let mut marker=None;
 let mut one=effect(grant(),1,&mut marker);assert_eq!(growth.advance(&mut canceled,&mut one).work,1);marker=None;
 let d=growth.close_demand().unwrap();let mut short=grant();short.maximum_release_bytes=d.release_bytes-1;
 let mut no=effect(short,1,&mut marker);assert_eq!(growth.close_step(&mut no).work,0);assert!(!growth.terminal_is_empty());
 let mut one=effect(grant(),1,&mut marker);assert_eq!(growth.close_step(&mut one).work,1);assert!(growth.terminal_is_empty());assert!(!growth.is_complete());
 for cut in 0..12 {
  let mut s=ArrayOverlapSweep::default();
  for i in 0..4 {let b=[i*2,i,i*2,i];loop{match s.record_step(b,1).1{OverlapRecordStatus::Progress=>{},OverlapRecordStatus::NeedStorage(_)=>grow(&mut s),OverlapRecordStatus::Inserted=>break,_=>panic!("seed")}}}
  let b=[20,0,20,0];loop{match s.record_step(b,1).1{OverlapRecordStatus::Progress=>{},OverlapRecordStatus::NeedStorage(_)=>break,_=>panic!("growth expected")}}
  let mut g=OverlapGrowth::new(&s,s.next_storage().unwrap()).unwrap();let mut marker=None;
  for _ in 0..cut {if g.is_complete(){break}let mut e=effect(grant(),1,&mut marker);g.advance(&mut s,&mut e).result.unwrap();marker=None;}
  while !g.terminal_is_empty(){let d=g.close_demand().unwrap();let mut short=grant();short.maximum_release_bytes=d.release_bytes.saturating_sub(1);let mut e=effect(short,1,&mut marker);if d.release_bytes>0{assert_eq!(g.close_step(&mut e).work,0)}let mut e=effect(grant(),1,&mut marker);assert_eq!(g.close_step(&mut e).work,1);marker=None;}
  loop{match s.record_step(b,1).1{OverlapRecordStatus::Progress=>{},OverlapRecordStatus::NeedStorage(_)=>grow(&mut s),OverlapRecordStatus::Inserted=>break,_=>panic!("resume")}}
  loop{let(_,status)=s.advance(1);if status==overlap::OverlapStatus::Clear{break}assert_eq!(status,overlap::OverlapStatus::Pending)}
 }
 println!("overlap paid growth: empty/populated, one-item, short grants, original retirement and cancellation passed");
}
'''.replace("SCRATCH",str(scratch)).replace("OVERLAP",str(overlap))
with tempfile.TemporaryDirectory(prefix="overlap-growth-",dir=ticket/"🗑️generated") as d:
 source=Path(d)/"law.rs";exe=Path(d)/"law";source.write_text(head+law)
 subprocess.run([shutil.which("rustc"),"--edition=2021",str(source),"-o",str(exe)],check=True,timeout=30)
 subprocess.run([str(exe)],check=True,timeout=30)
