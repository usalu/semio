"""🧪 Exercise the actual shared-cell route with shaped native source turns."""
from pathlib import Path
import subprocess,tempfile
ticket=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧳️retained-store/shared-cell-route.rs").resolve()
support=r'''
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_inferences;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_retained_inverse;
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{pub mod snapshot{pub use crate::XlsxSnapshot;}pub mod inferences{pub mod cell_address{pub use crate::XlsxCellAddress;}}}}}}}
#[derive(Default,Clone,Copy)]pub struct RetirementDemand{copy_bytes:usize,depth:usize}
#[derive(Default,Clone,Copy)]pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
impl RetainedCloneProgress{fn checked_add(self,p:Self)->Result<Self,ValueError>{Ok(Self{copied_items:self.copied_items+p.copied_items,copied_bytes:self.copied_bytes+p.copied_bytes})}fn saturating_add(self,p:Self)->Self{Self{copied_items:self.copied_items+p.copied_items,copied_bytes:self.copied_bytes+p.copied_bytes}}}
#[derive(Debug)]pub struct ValueError;impl ValueError{fn invariant(_:&str)->Self{Self}fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}fn retained_progress(&self)->RetainedCloneProgress{Default::default()}}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}impl RetainedCloneStep{fn progress(&self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>*p}}}
pub struct RetainedWorkOutcome<T>{result:Result<T,ValueError>,work:u128}
pub struct XlsxSnapshot;pub struct XlsxCellAddress{kind:u8}
pub mod retained_clone{
 #[derive(Clone,Copy,PartialEq,Eq)]pub struct OriginalSourceTurnIssuerIdentity(pub u8);pub struct Turn(pub u8);impl Turn{pub fn issuer(&self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity(self.0)}}
 pub struct RetainedCloneRef<'a,T>{pub v:&'a T,pub id:u64}impl<T> Copy for RetainedCloneRef<'_,T>{}impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}impl<T> RetainedCloneRef<'_,T>{pub fn reference_identity(self)->(u64,usize,usize,usize){(self.id,0,0,0)}}
 pub fn retained_clone_grant_admits(grant:usize,d:crate::RetirementDemand)->bool{grant>=d.copy_bytes}
}
use retained_clone::RetainedCloneRef as Ref;
pub struct RetainedAllocationEffect<'a>{work:&'a mut u128,remaining:u64,grant:usize,turn:retained_clone::Turn}
impl RetainedAllocationEffect<'_>{fn work_source_turn(&self)->Option<&retained_clone::Turn>{Some(&self.turn)}fn performed_work(&self)->u128{*self.work}fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.remaining<n{return Ok(false)}self.remaining-=n;*self.work+=u128::from(n);Ok(true)}fn grant(&self)->usize{self.grant}}
fn effect<'a>(work:&'a mut u128,d:RetirementDemand,n:u64,issuer:u8)->RetainedAllocationEffect<'a>{RetainedAllocationEffect{work,remaining:n,grant:d.copy_bytes,turn:retained_clone::Turn(issuer)}}
pub enum StoreCellSourceStatus{Progress,NeedWork(usize),Accepted,Stale,UnsupportedSharedString,UnsupportedDepth}
pub struct StoreCellSourceTurn{status:StoreCellSourceStatus,progress:RetainedCloneProgress}
pub struct StoreCellSource{kind:u8}
impl StoreCellSource{
 fn receive_demand()->RetirementDemand{RetirementDemand{copy_bytes:8,depth:1}}
 fn receive(_:Ref<'_,XlsxSnapshot>,address:Ref<'_,XlsxCellAddress>,out:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{assert!(e.performed(1)?);*out=Some(Self{kind:address.v.kind});Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:8}))}
 fn advance_demand(_:usize)->Result<RetirementDemand,ValueError>{Ok(Self::receive_demand())}
 fn advance(&mut self,_:Ref<'_,XlsxSnapshot>,_:Ref<'_,XlsxCellAddress>,maximum:usize,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<StoreCellSourceTurn>{let before=e.performed_work();let result=(||{assert!(e.performed(1)?);Ok(StoreCellSourceTurn{status:if maximum==3{StoreCellSourceStatus::NeedWork(5)}else{match self.kind{0=>StoreCellSourceStatus::Accepted,1=>StoreCellSourceStatus::UnsupportedSharedString,2=>StoreCellSourceStatus::Stale,_=>StoreCellSourceStatus::UnsupportedDepth}},progress:RetainedCloneProgress{copied_items:1,copied_bytes:8}})})();RetainedWorkOutcome{result,work:e.performed_work()-before}}
 fn retire(out:&mut Option<Self>,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{assert!(e.performed(1)?);*out=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:8}))}
}
'''
law=r'''
use route::{SharedCellRoute as Route,SharedCellRouteStep as Step};
fn main(){let snapshot=XlsxSnapshot;let s=Ref{v:&snapshot,id:1};for kind in 0..4{let address=XlsxCellAddress{kind};let a=Ref{v:&address,id:2};for cancel in [false,true]{let mut used=0;let mut slot=None;let(d,w)=Route::receive_quote();assert!(Route::receive(s,a,&mut slot,&mut effect(&mut used,d,w-1,7)).result.unwrap().is_none());assert_eq!(used,0);Route::receive(s,a,&mut slot,&mut effect(&mut used,d,w,7)).result.unwrap().unwrap();if !cancel{let owner=slot.as_mut().unwrap();let(d,w)=owner.advance_quote(3).unwrap();assert_eq!(w,0);let before=used;assert!(matches!(owner.advance(s,a,3,&mut effect(&mut used,d,w,7)).result.unwrap(),Step::NeedWork(_,4)));assert_eq!(used,before);let(d,w)=owner.advance_quote(4).unwrap();assert_eq!(w,4);let before=used;assert!(owner.advance(s,a,4,&mut effect(&mut used,d,w-1,7)).result.is_ok());assert_eq!(used,before);let before=used;let turn=owner.advance(s,a,4,&mut effect(&mut used,d,w,7));assert!(matches!(turn.result.unwrap(),Step::NeedWork(_,6)));assert!(used-before<=4);let(d,w)=owner.advance_quote(8).unwrap();assert_eq!(w,8);let before=used;assert!(matches!(owner.advance(s,a,8,&mut effect(&mut used,d,w-1,7)).result.unwrap(),Step::Progress(_)));assert_eq!(used,before);assert!(owner.advance(s,a,8,&mut effect(&mut used,d,w,8)).result.is_err());let foreign_s=Ref{v:&snapshot,id:99};let foreign_a=Ref{v:&address,id:99};let before=used;assert!(owner.advance(foreign_s,a,8,&mut effect(&mut used,d,w,7)).result.is_err());assert!(owner.advance(s,foreign_a,8,&mut effect(&mut used,d,w,7)).result.is_err());assert_eq!(used,before);let before=used;let outcome=owner.advance(s,a,8,&mut effect(&mut used,d,w,7)).result.unwrap();assert!(used-before<=8);assert!(matches!((kind,outcome),(0,Step::Other(_))|(1,Step::Shared(_))|(2,Step::Stale(_))|(3,Step::UnsupportedDepth(_))));}while let Some(owner)=slot.as_ref(){let(d,w)=owner.close_quote();assert!(Route::close(&mut slot,&mut effect(&mut used,d,w,8)).result.is_err());Route::close(&mut slot,&mut effect(&mut used,d,w,7)).result.unwrap();}}}}
'''
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+f'\n#[path="{base}"] mod route;\n'+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=60)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Actual source-bound route preserves shared/other distinction, paid denial, issuer checks and cancellation")
