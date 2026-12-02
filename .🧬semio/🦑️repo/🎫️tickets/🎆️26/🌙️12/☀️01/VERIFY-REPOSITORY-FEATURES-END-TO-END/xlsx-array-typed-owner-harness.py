"""🧪 Compile staged typed input against a minimal local contract model."""
from pathlib import Path
import shutil, subprocess, tempfile

root = Path(__file__).parent
cursor = (root / "xlsx-array-field-cursor.rs").read_text()
anchor = "    /// 🛑 Seals the cursor; the enclosing retained owner funds the state transition."
addition = """    pub fn retained_formula_capacity(&self) -> usize { self.formula.as_ref().map_or(0, String::capacity) }
    pub fn retains_formula(&self) -> bool { self.formula.is_some() }
    pub fn retirement_transfer_demand() -> Grant { header(2 * size_of::<Option<String>>()) }
    pub fn take_retirement_formula(&mut self, output: &mut Option<String>, grant: Grant) -> bool { if self.phase != Phase::Closing || self.formula.is_none() || output.is_some() || !allows(grant, Self::retirement_transfer_demand()) { return false; } *output = self.formula.take(); true }
    pub fn retirement_is_empty(&self) -> bool { self.formula.is_none() }
"""
assert cursor.count(anchor) == 1
harness = r"""
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_contract;
extern crate self as store;
const XLSX_MAX_COLUMN:u32=16383; const XLSX_MAX_ROW:u32=1048576;
static FORCE_EXCESS:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
fn force_excess()->bool{FORCE_EXCESS.load(std::sync::atomic::Ordering::SeqCst)}
#[path="RANGE"] mod live_range;
use live_range::ArrayRangeCursor;
#[path="CURSOR"] mod array_field_cursor;
#[path="OWNER"] mod owner;
pub mod editing { pub enum SnapshotEditingCommand<C>{Native(C),Edit} }
pub enum XlsxEditorCommand { CreateArrayFormula{sheet_name:String,range:String,value:String}, Other }
#[derive(Clone,Copy,Debug,Default)] pub struct RetirementDemand {pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
#[derive(Clone,Copy,Debug,Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
#[derive(Debug)] pub enum ValueRefusalKind {InvariantViolated,Canceled,InvalidValue,AllocationFailed}
#[derive(Debug)] pub struct ValueError {pub progress:RetainedCloneProgress}
impl ValueError { pub fn invariant(_: &'static str)->Self{Self{progress:Default::default()}} pub fn literal(_:ValueRefusalKind,_:&'static str)->Self{Self{progress:Default::default()}} pub fn with_retained_progress(mut self,p:RetainedCloneProgress)->Self{self.progress=p;self} }
#[derive(Debug)] pub struct OriginalTurnFailure {pub receipt_refusal:Option<ValueError>}
impl From<ValueError> for OriginalTurnFailure {fn from(_:ValueError)->Self{Self{receipt_refusal:None}}}
impl OriginalTurnFailure {pub fn debit_original(e:ValueError,c:&mut StepContext)->Self{Self{receipt_refusal:c.consume_retained(e.progress).err()}}}
#[derive(Clone,Copy)] pub struct OriginalSourceBinding(u8);
impl OriginalSourceBinding {pub fn borrow(c:&StepContext)->Self{Self(c.source)} pub fn matches(self,c:&StepContext)->bool{self.0==c.source}}
#[derive(Clone,Copy)] pub struct Wallet {pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize}
pub struct StepContext<'a> {pub source:u8,pub wallet:Wallet,pub fuel:u64,pub canceled:bool,pub capacity:usize,pub marker:std::marker::PhantomData<&'a ()>}
impl StepContext<'_> {
 pub fn is_cancelled(&self)->bool{self.canceled} pub fn should_yield(&self)->bool{false} pub fn fuel_remaining(&self)->u64{self.fuel}
 pub fn retained_grant(&self)->Wallet{self.wallet} pub fn retained_work_can_enter(&self,d:RetirementDemand)->bool{d.copy_bytes<=self.wallet.maximum_copy_bytes&&d.capacity_bytes<=self.wallet.maximum_capacity_bytes&&d.release_bytes<=self.wallet.maximum_release_bytes}
 pub fn consume_retained(&mut self,p:RetainedCloneProgress)->Result<(),ValueError>{self.capacity+=p.retained_capacity_bytes; if p.copied_bytes>self.wallet.maximum_copy_bytes||p.retained_capacity_bytes>self.wallet.maximum_capacity_bytes{Err(ValueError::invariant("receipt"))}else{Ok(())}}
 pub fn consume_fuel(&mut self,n:u64){self.fuel=self.fuel.saturating_sub(n)}
}
pub trait ErasedSnapshotRetirement {} struct Retiring(String); impl ErasedSnapshotRetirement for Retiring{}
pub enum RetainedCloneStep {Progress(RetainedCloneProgress)}
pub struct RetainedWorkOutcome {pub result:Result<RetainedCloneStep,ValueError>,pub work:u64}
pub enum RetainedWorkPoll {Complete(RetainedWorkOutcome)}
pub enum InteractiveJobCloseStep {Complete{progress:RetainedCloneProgress},Pending}
pub struct Effect {wallet:Wallet} impl Effect {pub fn grant(&self)->Wallet{self.wallet}}
pub fn close_original_retained_step(c:&mut StepContext,d:RetirementDemand,f:impl FnOnce(Wallet)->RetainedWorkOutcome)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{if !c.retained_work_can_enter(d){return Ok(InteractiveJobCloseStep::Pending)} let turn=f(c.wallet);c.consume_fuel(turn.work);let RetainedCloneStep::Progress(p)=turn.result?; c.consume_retained(p)?; Ok(InteractiveJobCloseStep::Pending)}
pub fn close_original_source_effect_step(c:&mut StepContext,d:RetirementDemand,f:impl FnOnce(&mut Effect)->RetainedWorkPoll)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{if !c.retained_work_can_enter(d){return Ok(InteractiveJobCloseStep::Pending)}let mut e=Effect{wallet:c.wallet};let RetainedWorkPoll::Complete(turn)=f(&mut e);let RetainedCloneStep::Progress(p)=turn.result?;c.consume_retained(p)?;Ok(InteractiveJobCloseStep::Pending)}
pub mod os_store {pub mod snapshot_read {use super::super::*;
 pub fn artifact_retirement_owned_birth_demands<T>(_:&Option<T>)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 pub fn artifact_retirement_box_demands(_:&Box<dyn ErasedSnapshotRetirement>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 pub fn artifact_retirement_admit_owned(value:&mut Option<String>,active:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:&mut Effect)->RetainedWorkOutcome{*active=Some(Box::new(Retiring(value.take().unwrap())));RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1}}
 pub fn artifact_retirement_box_close_step(active:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:usize,_:&mut Effect)->RetainedWorkPoll{active.take();RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1})}
}}
fn context()->StepContext<'static>{StepContext{marker:std::marker::PhantomData,source:1,wallet:Wallet{maximum_copy_bytes:10000,maximum_capacity_bytes:10000,maximum_release_bytes:10000},fuel:10000,canceled:false,capacity:0}}
#[test] fn typed_receive_validate_transfer_and_retire() {
 use editing::SnapshotEditingCommand as S; use owner::{TypedArrayInput,InputTurn};
 let mut command=S::Native(XlsxEditorCommand::CreateArrayFormula{sheet_name:"Sheet1".into(),range:" B2:B4 ".into(),value:"=é+1".into()});
 let mut c=context(); let mut input=TypedArrayInput::default(); let original=input.receive_original_command(&mut command,&mut c).unwrap();assert!(original);
 if let S::Native(XlsxEditorCommand::CreateArrayFormula{sheet_name,range,value})=&command {assert!(sheet_name.is_empty()&&range.is_empty()&&value.is_empty())}else{panic!()}
 let mut out=None; loop {match input.step(&mut out,&mut c).unwrap(){InputTurn::Validated=>break, InputTurn::Advanced=>{}, _=>panic!()}}
 let (sheet,bounds,formula)=out.take().unwrap().into_parts();assert_eq!((sheet.as_str(),bounds,formula.as_str()),("Sheet1",(2,1,4,1),"é+1"));assert!(c.capacity>=formula.len());
 for _ in 0..100 {if input.terminal_is_empty(){return}input.close_step(&mut c).unwrap();}panic!("close did not finish")
}
#[test] fn allocation_refusal_preserves_actual_capacity_for_retirement(){
 use editing::SnapshotEditingCommand as S; use owner::{TypedArrayInput,InputTurn};
 FORCE_EXCESS.store(true,std::sync::atomic::Ordering::SeqCst);
 let mut c=context(); let mut input=TypedArrayInput::default(); let mut command=S::Native(XlsxEditorCommand::CreateArrayFormula{sheet_name:"S".into(),range:"A1".into(),value:"=long formula".into()});
 input.receive_original_command(&mut command,&mut c).unwrap(); let mut out=None;
 loop {match input.step(&mut out,&mut c){Ok(InputTurn::Advanced)=>{},Err(_)=>break,_=>panic!()}}
 FORCE_EXCESS.store(false,std::sync::atomic::Ordering::SeqCst);
 assert!(c.capacity>=12);assert!(out.is_none());for _ in 0..100 {if input.terminal_is_empty(){return}input.close_step(&mut c).unwrap();}panic!("refused owner did not close")
}
#[test] fn short_grant_and_cancel_leave_typed_command_owned(){use editing::SnapshotEditingCommand as S;use owner::TypedArrayInput;let mut c=context();let mut input=TypedArrayInput::default();let mut command=S::Native(XlsxEditorCommand::CreateArrayFormula{sheet_name:"Sheet1".into(),range:"A1".into(),value:"=1".into()});c.wallet.maximum_copy_bytes=0;assert!(!input.receive_original_command(&mut command,&mut c).unwrap());c.canceled=true;assert!(input.receive_original_command(&mut command,&mut c).is_err());if let S::Native(XlsxEditorCommand::CreateArrayFormula{sheet_name,..})=command{assert_eq!(sheet_name,"Sheet1")}else{panic!()}}
"""
line = next(line for line in (root / "xlsx-array-field-cursor-tests.rs").read_text().splitlines() if "mod live_range;" in line)
range_path = (root / line.split('"')[1]).resolve()
with tempfile.TemporaryDirectory(prefix="xlsx-owner-", dir=root / "🗑️generated") as folder:
    temp=Path(folder)
    (temp/"cursor.rs").write_text(cursor.replace(anchor, addition + anchor).replace("if actual > grant.capacity {", "if actual > grant.capacity || crate::force_excess() {"))
    source=harness.replace("RANGE",str(range_path)).replace("CURSOR",str(temp/"cursor.rs")).replace("OWNER",str((root/"xlsx-array-typed-owner.rs").resolve()))
    (temp/"tests.rs").write_text(source)
    exe=temp/"tests"
    subprocess.run([shutil.which("rustc"),"--edition=2021","--test",str(temp/"tests.rs"),"-o",str(exe)],check=True,timeout=30)
    subprocess.run([str(exe),"--test-threads=1"],check=True,timeout=30)
