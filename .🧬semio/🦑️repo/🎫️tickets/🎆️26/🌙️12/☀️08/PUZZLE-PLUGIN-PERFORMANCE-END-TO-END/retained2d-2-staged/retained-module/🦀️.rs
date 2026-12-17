//! 🧳️ Funded sparse application of the Puzzle2d meta fragment: manifest id and kind catalogs exchange through the shared row patch under the central capability.
use super::{Puzzle2dKindCompatibilityDelta,Puzzle2dMetaPatch};
use crate::standards::v1::subsets::any::schema::records::{Puzzle2dKindCatalogs,Puzzle2dMeta};
use protocol::{ApplyCapability,MutationMessage,RetainedDiffFragment,RetainedDiffApply,RetainedDiffPreflightAdvance,retained_mutation_demand_fits};
use replication::retained::{Done,Reply,RetainedPatchDiffApply,conclude};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,paged::PagedUtf8,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef}};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::mem::size_of;

type Text=PagedUtf8<{usize::MAX}>;
protocol::retained_empty_option_patch!(Puzzle2dMetaPatch { manifest_id, kind_compatibility, kind_catalogs });
protocol::retained_row_patch!(pub retained_meta_fields for Puzzle2dMetaPatch => Puzzle2dMeta { manifest_id: Option<Text>, kind_catalogs: Option<Puzzle2dKindCatalogs> });

/// 🚦️ The meta fragment validates once that no unfunded kind-compatibility delta rides along, then stages and exchanges its two sparse fields through the shared patch application.
pub struct Puzzle2dMetaApply{inner:RetainedPatchDiffApply<Puzzle2dMeta,Puzzle2dMetaPatch>,checked:bool,refused:bool}
impl RetainedDiffFragment<Puzzle2dMeta> for Puzzle2dMetaPatch{type FragmentApply=Puzzle2dMetaApply;}
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"Puzzle2d meta apply lost its validated phase")}
fn validation()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Puzzle2dKindCompatibilityDelta>>()+size_of::<u8>(),depth:1,..Default::default()}}
impl RetainedDiffApply<Puzzle2dMeta,Puzzle2dMetaPatch> for Puzzle2dMetaApply{
 fn new()->Self{Self{inner:RetainedPatchDiffApply::new(),checked:false,refused:false}}
 fn preflight_demand(&self,d:RetainedCloneRef<'_,Puzzle2dMetaPatch>,s:RetainedCloneRef<'_,Puzzle2dMeta>,p:RetainedCloneRef<'_,Puzzle2dMeta>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{if self.refused{return Err(invalid())}if self.checked{return self.inner.preflight_demand(d,s,p,body,max)}Ok(validation())}
 fn preflight_work_demand(&self,d:RetainedCloneRef<'_,Puzzle2dMetaPatch>,s:RetainedCloneRef<'_,Puzzle2dMeta>,p:RetainedCloneRef<'_,Puzzle2dMeta>,body:usize,max:u64)->Result<u64,ValueError>{if self.refused{return Err(invalid())}if self.checked{return self.inner.preflight_work_demand(d,s,p,body,max)}Ok(1)}
 fn preflight_reply<'r>(&mut self,d:RetainedCloneRef<'_,Puzzle2dMetaPatch>,s:RetainedCloneRef<'_,Puzzle2dMeta>,p:RetainedCloneRef<'_,Puzzle2dMeta>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,receiving:&mut NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{
  if self.refused{return Err(invalid())}
  if self.checked{return self.inner.preflight_reply(d,s,p,body,max,effect,receiving,reply,recover)}
  let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedDiffPreflightAdvance,RetirementPollExit>=(||{
   if recover{return Err(invalid().into())}
   let demand=self.preflight_demand(d,s,p,body,max)?;
   if max==0||effect.remaining_work_units()?<1||!retained_mutation_demand_fits(demand,grant){return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))}
   if !effect.performed(1)?{return Err(invalid().into())}
   work=1;self.checked=true;
   let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
   if d.get().kind_compatibility.is_none(){Ok(RetainedDiffPreflightAdvance::Progress(progress))}else{self.refused=true;Ok(RetainedDiffPreflightAdvance::Ready(progress,false))}
  })();
  conclude(effect,base,result,work,RetainedDiffPreflightAdvance::progress,reply)
 }
 fn take_messages(&mut self)->Vec<MutationMessage>{Vec::new()}
 fn commit_demand(&self,d:RetainedCloneRef<'_,Puzzle2dMetaPatch>,s:RetainedCloneRef<'_,Puzzle2dMeta>,p:&Puzzle2dMeta,body:usize)->Result<RetirementDemand,ValueError>{self.inner.commit_demand(d,s,p,body)}
 fn commit_work_demand(&self,d:RetainedCloneRef<'_,Puzzle2dMetaPatch>,s:RetainedCloneRef<'_,Puzzle2dMeta>,p:&Puzzle2dMeta,body:usize)->Result<u64,ValueError>{self.inner.commit_work_demand(d,s,p,body)}
 fn commit(&mut self,d:RetainedCloneRef<'_,Puzzle2dMetaPatch>,s:RetainedCloneRef<'_,Puzzle2dMeta>,p:&mut Puzzle2dMeta,effect:&mut RetainedAllocationEffect<'_>,c:ApplyCapability)->OriginalRetirementOutcome{self.inner.commit(d,s,p,effect,c)}
 fn begin_close(&mut self){self.inner.begin_close();}
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.inner.close_demand(body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.inner.close_work_demand(body)}
 fn requires_original_birth(&self)->bool{self.inner.requires_original_birth()}
 fn requires_original_control(&self)->bool{self.inner.requires_original_control()}
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{self.inner.close_original_birth_step(original,grant)}
 fn close_reply<'r>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.inner.close_reply(original,body,effect,reply,recover)}
 fn terminal_is_empty(&self)->bool{self.inner.terminal_is_empty()}
}
