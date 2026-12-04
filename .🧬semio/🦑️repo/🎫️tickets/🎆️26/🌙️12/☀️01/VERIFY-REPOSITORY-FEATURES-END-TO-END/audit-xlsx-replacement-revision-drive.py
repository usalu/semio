"""🧪 Exercise paid revision scheduling over actual selected inverse views."""
from pathlib import Path
import tempfile,subprocess
ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-replacement-inverse-views.py"
scope={"__file__":str(fixture),"__name__":"replacement_revision_drive_fixture"}
exec(compile(fixture.read_text().split("\nwith tempfile.TemporaryDirectory",1)[0],str(fixture),"exec"),scope)
support=scope["support"]
support=support.replace("pub mod revision {","pub mod revision {pub use crate::{RevisionHashStream,XmlNode};",1)
support += r"""
pub enum ValueRefusalKind{UnsupportedOwner} impl ValueError{fn literal(_:ValueRefusalKind,s:&'static str)->Self{Self(s)}}
pub use inverse_views::{quote_replacement_inverse_views,replacement_inverse_views_quote,project_replacement_inverse_views};
#[derive(Default)]pub struct RevisionHashStream;
#[derive(Clone,Copy)]pub struct ReplacementCellSources<'a,'b,'c>{worksheet:Ref<'a,XmlNode>,before:Ref<'b,XmlNode>,after:Ref<'c,XmlNode>,path:[usize;3]}
pub enum ReplacementRevisionStep{Progress(RetainedCloneProgress),NeedBudget(RetainedCloneProgress,usize),NeedFrames(RetainedCloneProgress,usize),NeedWorkbookPath(RetainedCloneProgress,usize),NeedSharedStringPath(RetainedCloneProgress,usize),Ready(RetainedCloneProgress)}
pub struct ReplacementRevisionScratch<'a>{frames:&'a mut[u8],workbook_path:&'a mut[u8],shared_string_path:&'a mut[u8]}
pub struct ReplacementCellRevision{step:usize,ids:[(u64,usize,usize,usize);3],issuer:retained_clone::OriginalSourceTurnIssuerIdentity}
impl ReplacementCellRevision{
 fn custody_quote()->RetirementDemand{RetirementDemand{copy_bytes:8,depth:1,..Default::default()}}
 fn receive(_:Ref<'_,XlsxSnapshot>,s:ReplacementCellSources<'_,'_,'_>,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
  let before=effect.performed_work();let result=if effect.performed(8).unwrap(){*out=Some(Self{step:0,ids:[s.worksheet.reference_identity(),s.before.reference_identity(),s.after.reference_identity()],issuer:effect.work_source_turn().unwrap().issuer()});Ok(Some(Default::default()))}else{Ok(None)};RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 fn advance_quote(work:usize)->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:8,depth:1,..Default::default()},work as u64+8))}
 fn advance(&mut self,_:Ref<'_,XlsxSnapshot>,s:ReplacementCellSources<'_,'_,'_>,scratch:ReplacementRevisionScratch<'_>,_:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<ReplacementRevisionStep>{
  let before=effect.performed_work();let result=(||{if self.ids!=[s.worksheet.reference_identity(),s.before.reference_identity(),s.after.reference_identity()]||effect.work_source_turn().unwrap().issuer()!=self.issuer{return Err(ValueError("revision source"))}assert!(effect.performed(8)?);self.step+=1;Ok(if scratch.frames.len()<2{ReplacementRevisionStep::NeedFrames(Default::default(),2)}else if scratch.workbook_path.len()<3{ReplacementRevisionStep::NeedWorkbookPath(Default::default(),3)}else if scratch.shared_string_path.len()<4{ReplacementRevisionStep::NeedSharedStringPath(Default::default(),4)}else if self.step<4{ReplacementRevisionStep::Progress(Default::default())}else{ReplacementRevisionStep::Ready(Default::default())})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 fn retire(out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=if effect.performed(1).unwrap(){*out=None;Ok(Some(Default::default()))}else{Ok(None)};RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}
mod revision_frames{
 use super::*;
 pub type RevisionBytes=RevisionFrames;
 #[derive(Default)]pub struct RevisionFrames{values:Vec<u8>,target:Option<usize>,issuer:Option<retained_clone::OriginalSourceTurnIssuerIdentity>}
 impl RevisionFrames{
  pub fn pending(&self)->bool{self.target.is_some()}
  pub fn empty(&self)->bool{self.target.is_none()&&self.values.is_empty()&&self.issuer.is_none()}
  pub fn slice(&mut self)->Result<&mut[u8],ValueError>{if self.pending(){Err(ValueError("pending"))}else{Ok(&mut self.values)}}
  pub fn request(&mut self,n:usize,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{self.target=Some(n);self.issuer=Some(effect.work_source_turn().unwrap().issuer());Ok(())}
  pub fn quote(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((base_quote(),1))}
  pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{let before=effect.performed_work();let result=if effect.performed(1).unwrap(){self.values.resize(self.target.take().unwrap(),0);Ok(RetainedCloneStep::Complete(Default::default()))}else{Ok(RetainedCloneStep::Progress(Default::default()))};RetainedWorkOutcome{result,work:effect.performed_work()-before}}
  pub fn close_quote(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((base_quote(),1))}
  pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{let before=effect.performed_work();let result=if effect.performed(1).unwrap(){self.values.clear();self.target=None;self.issuer=None;Ok(RetainedCloneStep::Complete(Default::default()))}else{Ok(RetainedCloneStep::Progress(Default::default()))};RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 }
}
"""
root=scope["root"].with_name("replacement-revision.rs")
mounts=scope["mounts"]+f'\n#[path="{root.resolve()}"] mod revision_driver;'
needle='     let before=used;RECOVER.with(|v|v.set(true));ACTION.with(|v|v.set(72));'
extra=r'''
     for cut in [0,1,2,3,4,50] {
     let mut revision=revision_driver::ReplacementRevisionDrive::default();
     for turn in 1..100{
      if revision.proof().is_some()||turn>cut{break}
      RECOVER.with(|v|v.set(false));ACTION.with(|v|v.set(200+turn));
      let(d,w)=revision.quote(selected,snapshot,source,binding,patch,4096,4096).unwrap();let before=used;
      let denied=revision.advance(selected,snapshot,source,binding,patch,4096,4096,&mut issued(&mut used,&mut actual,d,w-1));denied.result.unwrap();assert_eq!(used,before);
      if turn>1 {let foreign=Ref{value:&diff,id:99};assert!(revision.advance(selected,snapshot,source,binding,foreign,4096,4096,&mut issued(&mut used,&mut actual,d,w)).result.is_err());let mut bad=issued(&mut used,&mut actual,d,w);bad.source=Some(Turn(8));assert!(revision.advance(selected,snapshot,source,binding,patch,4096,4096,&mut bad).result.is_err());}
      let mut next=issued(&mut used,&mut actual,d,w);next.source=Some(Turn(17));
      revision.advance(selected,snapshot,source,binding,patch,4096,4096,&mut next).result.unwrap();
     }
     if cut==50 {assert!(revision.proof().is_some());}
     let mut close=issued(&mut used,&mut actual,RetirementDemand{copy_bytes:4096,depth:10,capacity_bytes:4096,release_bytes:4096,..Default::default()},1);close.source=Some(Turn(17));
     revision.begin_close_paid(&mut close).result.unwrap();
     for _ in 0..20 {if revision.terminal_is_empty(){break}let(d,w)=revision.close_quote().unwrap();let mut next=issued(&mut used,&mut actual,d,w);next.source=Some(Turn(17));revision.close(&mut next).result.unwrap();}
     assert!(revision.terminal_is_empty());}
     RECOVER.with(|v|v.set(false));ACTION.with(|v|v.set(71));
'''
assert needle in scope["law"]
law=scope["law"].replace(needle,extra+needle)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+"\n"+mounts+"\n"+scope["scope"]["scope"]["scope"]["checks"]+scope["glue"].replace("struct ReplacementCellRevision;\n","").replace("struct ReplacementCellSources<'a,'b,'c>{worksheet:Ref<'a,XmlNode>,before:Ref<'b,XmlNode>,after:Ref<'c,XmlNode>,path:[usize;3]}\n","")+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=30)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Actual revision scheduler: paid original views, scratch growth, stable issuer and close passed with shaped revision/frame owners")
