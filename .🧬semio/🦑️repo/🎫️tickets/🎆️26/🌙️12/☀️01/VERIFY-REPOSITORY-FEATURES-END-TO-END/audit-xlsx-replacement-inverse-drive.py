"""🧪 Exercise actual inverse wrapper with shaped native capture child and real source scheduler."""
from pathlib import Path
import tempfile,subprocess
ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-replacement-revision-drive.py"
scope={"__file__":str(fixture),"__name__":"replacement_inverse_driver_fixture"}
exec(compile(fixture.read_text().split("\nwith tempfile.TemporaryDirectory",1)[0],str(fixture),"exec"),scope)
support=scope["support"]
support += r"""
pub use inverse_views::{ReplacementInverseViewsReceipt,recover_replacement_inverse_views};
pub unsafe trait ReplacementInverseRow<V>:Sized{}
unsafe impl ReplacementInverseRow<XlsxCellValue> for AuthoredDraft{}
pub struct StoreReplacementInverseDraft<M>{ready:bool,closing:bool,closed:bool,marker:std::marker::PhantomData<M>}
impl<M:ReplacementInverseRow<XlsxCellValue>+retirement::RetireOwned> StoreReplacementInverseDraft<M>{
 fn receive_quote()->(RetirementDemand,u64){(base_quote(),1)}
 fn receive(_: &StoreReplacementSelection,_:ReplacementInverseSources<'_>,_:&ReplacementCellRevision,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=if effect.performed(1).unwrap(){*out=Some(Self{ready:false,closing:false,closed:false,marker:Default::default()});Ok(Some(Default::default()))}else{Ok(None)};RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 fn ready(&self)->bool{self.ready}
 fn advance_quote(&self,_:&StoreReplacementSelection,_:ReplacementInverseSources<'_>,_:usize,_:u64)->Result<(RetirementDemand,u64),ValueError>{Ok((base_quote(),1))}
 fn advance_into<'r>(&mut self,_:&StoreReplacementSelection,_:ReplacementInverseSources<'_>,_:&ReplacementCellRevision,_:usize,_:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  if !recover{assert!(effect.performed(1)?);Ok(None)}else{self.ready=true;Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
 }
 fn take_quote()->RetirementDemand{base_quote()}
 fn take(&mut self,out:&mut Option<Vec<M>>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{assert!(effect.performed(1)?);*out=Some(Vec::new());Ok(RetainedCloneStep::Complete(Default::default()))}
 fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=if effect.performed(1).unwrap(){self.closing=true;Ok(Default::default())}else{Ok(Default::default())};RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 fn terminal_is_empty(&self)->bool{self.closed}
 fn close_quote(&self,_:usize)->Result<(RetirementDemand,u64),ValueError>{Ok((base_quote(),1))}
 fn requires_original_birth(&self)->bool{false}
 fn requires_original_control(&self)->bool{false}
 fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{unreachable!()}
 fn close_into<'r>(&mut self,_:Option<&mut OriginalRetirementCloseLoan<'_>>,_:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{assert!(effect.performed(1)?);self.closed=true;Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
}
"""
root=scope["root"].with_name("replacement-inverse.rs")
mounts=scope["mounts"]+f'\n#[path="{root.resolve()}"] mod inverse_driver;'
needle='     if cut==50 {assert!(revision.proof().is_some());}'
extra=r'''
     if cut==50 {
      let proof=revision.proof().unwrap();let mut inverse=inverse_driver::ReplacementInverseDrive::<AuthoredDraft>::default();let mut output=None;
      for turn in 1..100{
       if inverse.delivered(){break}
       RECOVER.with(|v|v.set(false));ACTION.with(|v|v.set(500+turn));
       let(q,w)=inverse.quote(selected,snapshot,source,binding,patch,proof,4096,4096).unwrap();let before=used;
       let denied=inverse.advance_into(selected,snapshot,source,binding,patch,proof,&mut output,4096,4096,&mut issued(&mut used,&mut actual,q,w-1),Reply::new(),false).unwrap();assert!(denied.is_some());assert_eq!(used,before);
       let step=inverse.advance_into(selected,snapshot,source,binding,patch,proof,&mut output,4096,4096,&mut issued(&mut used,&mut actual,q,w),Reply::new(),false).unwrap();
       if step.is_none(){
        assert!(inverse.pending());let before=used;RECOVER.with(|v|v.set(true));ACTION.with(|v|v.set(501+turn));
        assert!(inverse.advance_into(selected,snapshot,source,binding,patch,proof,&mut output,4096,4096,&mut issued(&mut used,&mut actual,q,0),Reply::new(),true).is_err());
        ACTION.with(|v|v.set(500+turn));inverse.advance_into(selected,snapshot,source,binding,patch,proof,&mut output,4096,4096,&mut issued(&mut used,&mut actual,q,0),Reply::new(),true).unwrap().unwrap().unwrap();assert_eq!(used,before);
       }
      }
      assert!(inverse.delivered()&&output.is_some());drop(output);
      RECOVER.with(|v|v.set(false));let q=RetirementDemand{copy_bytes:4096,depth:10,capacity_bytes:4096,release_bytes:4096,..Default::default()};
      inverse.begin_close_paid(&mut issued(&mut used,&mut actual,q,1)).result.unwrap();
      for _ in 0..50{if inverse.terminal_is_empty(){break}let(d,w)=inverse.close_quote(4096).unwrap();inverse.close_into(None,4096,&mut issued(&mut used,&mut actual,d,w),Reply::new(),false).unwrap().unwrap().unwrap();}
      assert!(inverse.terminal_is_empty());
     }
'''
assert needle in scope["law"]
law=scope["law"].replace(needle,needle+extra)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+"\n"+mounts+"\n"+scope["scope"]["scope"]["scope"]["scope"]["checks"]+scope["scope"]["glue"]+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=30)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Actual inverse wrapper: original views, pending recovery and paid child-first closure passed with shaped inverse child")
