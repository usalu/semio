"""🧮 Check StepContext-shaped polling receipts against the segmented revision future."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ticket=Path(__file__).parent
previous=(ticket/"xlsx-store-revision-source-harness.py").read_text()
prefix=previous.split("main=r'''",1)[0]
env={"__file__":str(ticket/"xlsx-store-revision-source-harness.py")}
exec(compile(prefix,str(ticket/"xlsx-store-revision-source-harness.py"),"exec"),env)
header=env["header"]
header=header.replace("struct StepContext<'a>{funded:bool,copy:usize,fuel:u64,charged:usize,marker:std::marker::PhantomData<&'a ()>}",r'''
#[derive(Clone,Copy,Default)] struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
#[derive(Clone,Copy)] struct Grant{maximum_items:usize,maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize,maximum_depth:usize}
struct Effect{work:u128} impl Effect {fn performed(&mut self,n:u64)->Result<bool,ValueError>{self.work+=u128::from(n);Ok(true)}}
struct StepContext<'a>{funded:bool,copy:usize,capacity:usize,release:usize,items:usize,total_items:usize,fuel:u64,charged:usize,cancelled:bool,retirement:bool,reject_post:bool,progress:RetainedCloneProgress,marker:std::marker::PhantomData<&'a ()>}
impl StepContext<'_>{
 fn is_cancelled(&self)->bool{self.cancelled} fn original_retirement_active(&self)->bool{self.retirement} fn should_yield(&self)->bool{self.fuel==0} fn retirement_should_yield(&self)->bool{self.fuel==0}
 fn original_source_total_grant(&self)->Grant{let mut grant=self.retained_grant();grant.maximum_items=self.total_items;grant}
 fn retained_grant(&self)->Grant{Grant{maximum_items:self.items,maximum_copy_bytes:self.copy,maximum_capacity_bytes:self.capacity,maximum_release_bytes:self.release,maximum_depth:1}}
 fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.funded&&self.fuel>0&&self.copy>=d.copy_bytes&&self.capacity>=d.capacity_bytes&&self.release>=d.release_bytes&&self.items>0)}
 fn with_original_source_effect<R>(&mut self,_:Grant,run:impl FnOnce(&mut Self,&mut Effect)->R)->Result<Option<(R,u128)>,ValueError>{if !self.funded||self.fuel==0{return Ok(None)}let mut e=Effect{work:0};let r=run(self,&mut e);Ok(Some((r,e.work)))}
 fn consume_fuel(&mut self,n:u64){self.fuel=self.fuel.saturating_sub(n)}
 fn consume_retained(&mut self,p:RetainedCloneProgress)->Result<(),ValueError>{if self.reject_post{return Err(ValueError)}if p.copied_items>self.items||p.copied_bytes>self.copy||p.retained_capacity_bytes>self.capacity||p.released_bytes>self.release{return Err(ValueError)}self.progress=p;Ok(())}
}
''')
header += "\n#[derive(Clone,Copy)] enum ValueRefusalKind {WorkLimit} impl ValueError {fn literal(_:ValueRefusalKind,_:&\'static str)->Self{Self}}\n"
header += "\n#[path = " + chr(34) + str((ticket / "xlsx-revision-poll-accounting-stage.rs").resolve()) + chr(34) + "] mod driver;\n"
main=r'''
fn input<'a>(owner:&'a Arc<XlsxSnapshot>,operation:&'a Operation)->ArtifactCommandInputs<'a,App>{ArtifactCommandInputs{snapshot:owner.as_ref(),snapshot_owner:Some(owner),operation}}
fn context()->StepContext<'static>{StepContext{funded:true,copy:usize::MAX,capacity:usize::MAX,release:usize::MAX,items:2,total_items:2,fuel:1,charged:0,cancelled:false,retirement:false,reject_post:false,progress:RetainedCloneProgress::default(),marker:std::marker::PhantomData}}
fn setup()->(Arc<XlsxSnapshot>,Operation,typed::StoreRevisionSource,typed::RevisionTurnBinding,Arc<AtomicBool>){
 let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(FIXTURE)}}]});let operation=Operation{generation:12,canonical_base_revision:[7;32]};
 let live=Arc::new(AtomicBool::new(true));let mut read=Some(SnapshotRead{owner:Arc::clone(&owner),live:Arc::clone(&live),generation:12,revision:[7;32],lease:71});let mut proof=Some(XlsxWorksheetAuthority{owner:Arc::downgrade(&owner),address:XlsxWorksheetAddress{value:42},index:0});let mut cx=context();let (source,binding)=typed::StoreRevisionSource::capture(&mut read,&mut proof,&input(&owner,&operation),&mut cx).unwrap().unwrap();(owner,operation,source,binding,live)
}
fn immediate(success:bool){
 let (owner,operation,source,binding,_live)=setup();let path:Arc<[usize]>=Arc::from([4usize,0,1]);let turns=Arc::new(std::sync::Mutex::new(future::RevisionPollTurn::default()));
 {let mut stale=turns.lock().unwrap();stale.work=99;stale.copied=99;stale.reserved=99;stale.released=99;}
 let fut:driver::RevisionFuture=Box::pin(async move{(source,path,if success {Ok(RevisionHashStream::default())} else {Err("immediate refusal")})});let mut d=driver::RevisionPollDriver::from_prepared(fut,turns,binding);let mut output=None;let mut denied=context();denied.copy=d.work_demand().unwrap().copy_bytes-1;
 assert_eq!(d.step(&input(&owner,&operation),&mut denied,&mut output).unwrap(),driver::RevisionPollStep::Waiting);assert_eq!(denied.fuel,1);assert!(output.is_none());let mut one_item=context();one_item.items=1;assert_eq!(d.step(&input(&owner,&operation),&mut one_item,&mut output).unwrap(),driver::RevisionPollStep::Waiting);assert_eq!(one_item.fuel,1);let mut impossible=context();impossible.items=1;impossible.total_items=1;assert!(d.step(&input(&owner,&operation),&mut impossible,&mut output).is_err());assert_eq!(impossible.fuel,1);
 let mut once=context();assert_eq!(d.step(&input(&owner,&operation),&mut once,&mut output).unwrap(),driver::RevisionPollStep::Complete);assert_eq!(once.fuel,0);assert_eq!(once.progress.copied_items,1);assert_eq!(once.progress.copied_bytes,std::mem::size_of::<Option<driver::RevisionOutput>>());let (source,_,result)=output.take().unwrap();if success {assert_eq!(result.unwrap(),RevisionHashStream::default())} else {assert_eq!(result.unwrap_err(),"immediate refusal")};let (read,_)=source.into_parts();assert_eq!(read.lease,71);
}
fn failed_settlement(){
 let (owner,operation,source,binding,_live)=setup();let path:Arc<[usize]>=Arc::from([0usize]);let turns=Arc::new(std::sync::Mutex::new(future::RevisionPollTurn::default()));let fut:driver::RevisionFuture=Box::pin(async move{(source,path,Err("retained"))});let mut d=driver::RevisionPollDriver::from_prepared(fut,turns,binding);let mut output=None;let mut cx=context();cx.reject_post=true;
 assert!(d.step(&input(&owner,&operation),&mut cx,&mut output).is_err());assert!(output.is_some());assert!(d.has_unsettled_receipt());let receipt=d.unsettled_receipt().unwrap();assert!(receipt.ready);assert_eq!((receipt.work,receipt.copied,receipt.reserved,receipt.released),(0,0,0,0));let mut retry=context();assert!(d.step(&input(&owner,&operation),&mut retry,&mut output).is_err());assert_eq!(retry.fuel,1);let (source,_,result)=output.take().unwrap();assert_eq!(result.unwrap_err(),"retained");let (read,_)=source.into_parts();assert_eq!(read.lease,71);
}
fn early_stale(){
 let (owner,operation,source,binding,live)=setup();let turns=Arc::new(std::sync::Mutex::new(future::RevisionPollTurn::default()));let fut:driver::RevisionFuture=Box::pin(future::poll_original_revision_guarded(source,|s:&typed::StoreRevisionSource|s.root(),Arc::from([4usize,0,1]),Arc::clone(&turns),|s:&typed::StoreRevisionSource|s.issuer_current()));let mut d=driver::RevisionPollDriver::from_prepared(fut,turns,binding);let mut output=None;live.store(false,Ordering::SeqCst);let mut done=false;for _ in 0..100 {let mut cx=context();if d.step(&input(&owner,&operation),&mut cx,&mut output).unwrap()==driver::RevisionPollStep::Complete {assert!(cx.progress.copied_items>=1);assert!(cx.progress.copied_bytes>=std::mem::size_of::<Option<driver::RevisionOutput>>());done=true;break;}}assert!(done);let (source,_,result)=output.take().unwrap();assert_eq!(result.unwrap_err(),"revision source authority changed");let (read,_)=source.into_parts();assert_eq!(read.lease,71);
}
fn segmented(cancel:bool){
 let (owner,operation,source,binding,_live)=setup();let turns=Arc::new(std::sync::Mutex::new(future::RevisionPollTurn::default()));let observer=Arc::clone(&turns);let fut:driver::RevisionFuture=Box::pin(future::poll_original_revision_guarded(source,|s:&typed::StoreRevisionSource|s.root(),Arc::from([4usize,0,1]),Arc::clone(&turns),|s:&typed::StoreRevisionSource|s.issuer_current()));let mut d=driver::RevisionPollDriver::from_prepared(fut,turns,binding);let mut output=None;let mut reserved=0;let mut released=0;let mut polls=0;let mut saw_page=false;let mut cancel_started=false;
 for _ in 0..100_000 {let mut cx=context();if cancel&&reserved>0&&!cancel_started{cx.cancelled=true;assert_eq!(d.step(&input(&owner,&operation),&mut cx,&mut output).unwrap(),driver::RevisionPollStep::CloseRequired);assert_eq!(cx.fuel,1);d.begin_close();cancel_started=true;let mut not_retirement=context();assert!(d.step(&input(&owner,&operation),&mut not_retirement,&mut output).is_err());assert_eq!(not_retirement.fuel,1);}if cancel_started{cx.retirement=true;}
  let demand=d.work_demand().unwrap();if demand.capacity_bytes>0&&!saw_page {let mut denied=context();denied.capacity=demand.capacity_bytes-1;denied.retirement=cancel_started;assert_eq!(d.step(&input(&owner,&operation),&mut denied,&mut output).unwrap(),driver::RevisionPollStep::Waiting);assert_eq!(denied.fuel,1);saw_page=true;}
  let status=d.step(&input(&owner,&operation),&mut cx,&mut output).unwrap();{let turn=observer.lock().unwrap();let outer=usize::from(status==driver::RevisionPollStep::Complete);let physical=usize::from(turn.copied!=0||turn.reserved!=0||turn.released!=0);assert_eq!(cx.progress.copied_items,physical+outer);assert_eq!(cx.progress.copied_bytes,turn.copied+outer*std::mem::size_of::<Option<driver::RevisionOutput>>());assert_eq!(cx.progress.retained_capacity_bytes,turn.reserved);assert_eq!(cx.progress.released_bytes,turn.released);}reserved+=cx.progress.retained_capacity_bytes;released+=cx.progress.released_bytes;if cx.progress.retained_capacity_bytes>0 {assert_eq!(d.work_demand().unwrap().capacity_bytes,0);}if cx.progress.released_bytes>0 {assert_eq!(d.work_demand().unwrap().release_bytes,0);}polls+=1;
  if status==driver::RevisionPollStep::Complete{break}
 }
 assert!(saw_page);assert_eq!(reserved,released);let (source,_,result)=output.take().expect("missing source output");if cancel{assert_eq!(result.unwrap_err(),"revision cancelled")}else{assert_eq!(result.unwrap().revision(),"REVISION");assert!(source.can_publish(&d.into_parts().ok().unwrap().2,&input(&owner,&operation)));}
}
fn main(){immediate(false);immediate(true);failed_settlement();early_stale();segmented(false);segmented(true);println!("StepContext-shaped revision polling receipts matched");}
'''.replace("FIXTURE",env["fixture_expr"]).replace("REVISION",env["fixture"]["revision"])
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as folder:
 path=Path(folder);source=path/"account.rs";binary=path/"account";source.write_text(header+env["address"][env["start"]:env["end"]]+main)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(source),"-o",str(binary)],check=True,timeout=45)
 subprocess.run([str(binary)],check=True,timeout=30)
