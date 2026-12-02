"""🧪 Exercise the phase cut with real seeded pinned traversal and an independent XML framing oracle."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
from xml.dom import minidom
ticket=Path(__file__).parent
scope={"__file__":str(ticket/"xlsx-store-revision-source-harness.py")}
setup=(ticket/"xlsx-store-revision-source-harness.py").read_text().split("main=r'''")[0]
exec(compile(setup,str(ticket/"xlsx-store-revision-source-harness.py"),"exec"),scope)
oracle=(ticket/"audit-xlsx-revision-address-stable.py").read_text()
exec(oracle[oracle.index("def length("):oracle.index("def string(")],scope)
root=minidom.parseString(scope["fixture"]["xml"]).documentElement
stream=b"prefix"+scope["framing"](root)+(4).to_bytes(8,"little")+b"".join(scope["framing"](c) for c in root.childNodes)+scope["full"](root.childNodes[4])+b"shared"
h=0xcbf29ce484222325
for b in stream:h=((h^b)*0x100000001b3)&((1<<64)-1)
expected=f"{h:016x}"
live=next(Path("✏️s").glob("**/📕️xlsx/**/🧭️worksheet-identity/🦀️.rs")).read_text()
a=live.index("    pub fn advance(",live.index("pub struct WorksheetIdentityCursor"))
b=live.index("    fn advance_dispatched(",a)
outer=live[a:b]
a=live.index("            13 => {",b)
b=live.index("            14 => {",a)
phase13=live[a:b]
production_dispatch = r'''
#[derive(Debug)] enum WorksheetIdentityStatus{Progress,NeedBudget(usize),Complete}
struct WorksheetIdentityPaths<'a>{workbook:&'a mut [u8],worksheet:&'a mut [u8],shared_strings:&'a mut [u8]}
struct WorksheetNamespace;impl WorksheetNamespace{fn namespace<'a>(&self,_:&[&'a XmlNode])->Option<&'a str>{Some("urn:spreadsheet")}}
struct WorksheetData;impl WorksheetData{fn advance(&mut self,_:&XmlNode,_:&str,_:usize)->Result<(usize,bool),&'static str>{Ok((1,true))}}
struct Identity{phase:u8,dispatch_paid:bool,worksheet_namespace:WorksheetNamespace,data:WorksheetData,hash:RevisionHashStream}
impl Identity {
fn worksheet_root<'a>(&self,s:&'a XlsxSnapshot)->Result<&'a XmlNode,&'static str>{s.xml_parts[1].document.root.as_ref().ok_or("missing root")}
fn worksheet_part_index(&self)->Option<usize>{Some(1)}
fn sheet_data_index(&self)->Option<usize>{Some(4)}
'''+outer+r'''
fn advance_dispatched(&mut self,snapshot:&XlsxSnapshot,_sheet_name:&str,_paths:WorksheetIdentityPaths<'_>,_frames:&mut [RevisionTreeFrame],budget:usize)->Result<(usize,WorksheetIdentityStatus),&'static str>{
use WorksheetIdentityStatus as S;
macro_rules! step { ($turn:expr, $next:expr) => {{ let (work, done) = $turn; if done { self.phase = $next; } return Ok((work, S::Progress)); }}; }
match self.phase {0=>{self.phase=13;Ok((1,S::Progress))},
'''+phase13+r'''
_=>Err("unexpected phase")}}
}
'''
stage=ticket/"xlsx-identity-phase14-cut-stage.rs"
handoff=ticket/"xlsx-identity-phase14-handoff-stage.rs"
adapter=ticket/"xlsx-identity-phase14-adapter-stage.rs"
scope["header"]=scope["header"].replace("fuel:u64,charged:usize,marker:", "fuel:u64,charged:usize,retiring:bool,marker:")
meter_stub=r'''
#[derive(Default)] struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
struct Effect;impl Effect{fn performed(&mut self,_:usize)->Result<bool,ValueError>{Ok(true)}}
impl StepContext<'_>{
fn original_retirement_active(&self)->bool{self.retiring}
fn retirement_should_yield(&self)->bool{!self.funded}
fn is_cancelled(&self)->bool{false}
fn should_yield(&self)->bool{!self.funded}
fn admit_work_step(&self,d:RetirementDemand)->Result<bool,OriginalTurnFailure>{Ok(self.funded&&self.fuel>0&&self.copy>=d.copy_bytes)}
fn consume_retained(&mut self,p:RetainedCloneProgress)->Result<(),OriginalTurnFailure>{if self.copy<p.copied_bytes{return Err(OriginalTurnFailure)}self.copy-=p.copied_bytes;self.charged+=p.copied_bytes;Ok(())}
fn retained_grant(&self){}
fn with_original_source_effect<T>(&mut self,_:(),f:impl FnOnce((),&mut Effect)->Result<T,ValueError>)->Result<Option<(Result<T,ValueError>,usize)>,OriginalTurnFailure>{Ok(Some((f((),&mut Effect),1)))}
fn consume_fuel(&mut self,n:u64){self.fuel=self.fuel.saturating_sub(n)}
}
'''

main=r'''
use std::{future::Future,task::{Context,Poll,Waker}};
use gate::*;
type WorksheetIdentityCursor=Identity;
type Source=phase14_adapter::Phase14Source;
fn run(mode:u8){
 let live=Arc::new(AtomicBool::new(true));let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:None}},Part{document:Document{root:Some(FIXTURE)}}]});
 let operation=Operation{generation:12,canonical_base_revision:[7;32]};
 let input=ArtifactCommandInputs::<App>{snapshot:owner.as_ref(),snapshot_owner:Some(&owner),operation:&operation};
 let mut read=Some(SnapshotRead{owner:Arc::clone(&owner),live:Arc::clone(&live),generation:12,revision:[7;32],lease:71});let mut captured=None;
 let mut cx=StepContext{funded:true,copy:0,fuel:1,charged:0,retiring:false,marker:std::marker::PhantomData};
 assert!(!Source::capture_metered(&mut read,&mut captured,&input,&mut cx).unwrap());assert!(read.is_some()&&captured.is_none());
 cx.copy=usize::MAX;assert!(Source::capture_metered(&mut read,&mut captured,&input,&mut cx).unwrap());assert!(read.is_none());assert!(cx.charged>0);
 let source=captured.take().unwrap();
 let mut seed=RevisionHashStream::default();seed.advance(b"prefix",6);
 let mut gate=IdentityGate::new(Identity{phase:0,dispatch_paid:false,worksheet_namespace:WorksheetNamespace,data:WorksheetData,hash:seed},&source).ok().unwrap();
 let mut workbook=[];let mut worksheet=[];let mut shared=[];let mut frames=[];
 for _ in 0..2 {gate.advance(&source,("Sheet1",WorksheetIdentityPaths{workbook:&mut workbook,worksheet:&mut worksheet,shared_strings:&mut shared},&mut frames,2)).unwrap().unwrap();}
 let turns=Arc::new(std::sync::Mutex::new(future::RevisionPollTurn::default()));
 let flight=gate.begin(source,Arc::from([4]),Arc::clone(&turns)).ok().unwrap();let mut fut=Box::pin(flight.run());
 let mut cx=Context::from_waker(Waker::noop());let mut done=None;
 for n in 0..100_000 {
  assert!(fut.as_mut().poll(&mut cx).is_pending());assert_eq!(turns.lock().unwrap().work,0);
  {let mut turn=turns.lock().unwrap();turn.funded=true;turn.copy_bytes=usize::MAX;turn.capacity_bytes=usize::MAX;turn.release_bytes=usize::MAX;if mode==2 && n==50 {turn.cancel=true;}}
  let poll=fut.as_mut().poll(&mut cx);assert!(turns.lock().unwrap().work<=1);
  if let Poll::Ready(value)=poll{done=Some(value);break}
 }
 let result=done.expect("real revision did not finish");
 let mut slot=Some(result);let mut output=None;
 let demand=handoff::handoff_demand::<Identity,Source>();
 let mut denied=StepContext{funded:true,copy:demand.copy_bytes-1,fuel:1,charged:0,retiring:false,marker:std::marker::PhantomData};
 if mode!=2 {assert_eq!(handoff::publish(&mut slot,&mut output,&mut denied,|_|true).unwrap(),handoff::HandoffTurn::Waiting);assert!(slot.is_some()&&output.is_none());}
 let mut stale=StepContext{funded:true,copy:demand.copy_bytes,fuel:1,charged:0,retiring:false,marker:std::marker::PhantomData};
 if mode==1{live.store(false,Ordering::SeqCst);}
 if mode!=0 {assert_eq!(handoff::publish(&mut slot,&mut output,&mut stale,|_|true).unwrap(),handoff::HandoffTurn::Stale);assert!(slot.is_some()&&output.is_none());}
 if mode==0 {
  assert_eq!(handoff::publish(&mut slot,&mut output,&mut stale,|_|false).unwrap(),handoff::HandoffTurn::Stale);
  assert_eq!(handoff::publish(&mut slot,&mut output,&mut stale,|_|true).unwrap(),handoff::HandoffTurn::Complete);assert_eq!(stale.charged,demand.copy_bytes);assert!(slot.is_none());
  let Some(handoff::Phase14Handoff::Continue(gate,source,_))=output else {panic!()};assert!(source.matches(&input));let read=source.into_read();assert_eq!(read.lease,71);assert!(std::ptr::eq(read.get(),owner.as_ref()));
  let mut identity=gate.into_identity().ok().unwrap();assert_eq!(identity.phase,15);identity.hash.advance(b"shared",6);println!("{}",identity.hash.revision());
 } else {
  let mut close=StepContext{funded:true,copy:demand.copy_bytes,fuel:1,charged:0,retiring:true,marker:std::marker::PhantomData};
  assert_eq!(handoff::retire(&mut slot,&mut output,&mut close).unwrap(),handoff::HandoffTurn::Complete);
  assert_eq!(close.charged,demand.copy_bytes);assert!(slot.is_none());
  let Some(handoff::Phase14Handoff::Retire(gate,source,_,result))=output else {panic!()};let read=source.into_read();assert_eq!(read.lease,71);assert!(std::ptr::eq(read.get(),owner.as_ref()));assert!(gate.into_identity().is_err());if mode==2{assert!(result.is_err());}
 }

}
fn main(){run(0);run(1);run(2);}
'''.replace("FIXTURE",scope["fixture_expr"])
(ticket/"🗑️generated").mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 source=Path(d)/"real.rs";binary=Path(d)/"real"
 source.write_text(scope["header"]+'\n#[path = "'+str(stage.resolve())+'"] mod gate;\nuse gate as phase14_cut;\n#[path = "'+str(handoff.resolve())+'"] mod phase14_handoff;\nuse phase14_handoff as handoff;\n#[path = "'+str(adapter.resolve())+'"] mod phase14_adapter;\n'+scope["address"][scope["start"]:scope["end"]]+meter_stub+production_dispatch+main)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(source),"-o",str(binary)],check=True,timeout=30)
 got=subprocess.check_output([str(binary)],text=True,timeout=30).strip()
 assert got==expected,(got,expected)
 print("real seeded phase14 future / independent XML / suffix:",got)
