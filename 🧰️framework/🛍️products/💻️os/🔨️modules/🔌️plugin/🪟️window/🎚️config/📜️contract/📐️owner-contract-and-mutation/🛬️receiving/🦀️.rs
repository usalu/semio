//! 🛬️ A declared Window vocabulary erases its real Pack receiver without substituting a cold decoder.
use super::*;
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,NativeConstructionStepOutcome,OriginalReceivingPrimary};use semio_framework_value_native_decoding_loan::NativeDecodeCloseControl;
use semio_os_store_codec_registry::native_snapshot::{OriginalArtifactPairReceiving,OriginalArtifactPairFailure,OriginalArtifactPackReceiving};
#[path="🌱️staged/🦀️.rs"]mod staged;
use staged::WindowPairAdmission;
pub type WindowConfigHistorySource=store::os_spr::history::OriginalHistorySource;
pub trait WindowConfigNativePairReceiving<P>:Send{
 fn demands(&self,pack:&[u8],spr:&[u8],native:&dyn NativeDecodeCloseControl,body:usize)->Result<RetirementDemand,OriginalArtifactPairFailure>;
 fn step(&mut self,pack:&[u8],spr:&[u8],native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,OriginalArtifactPairFailure>;
 fn nested_work(&self,pack:&[u8],body:usize,maximum_work_units:u64)->Result<Option<(u64,usize)>,OriginalArtifactPairFailure>;
 fn step_nested(&mut self,pack:&[u8],native:&mut NativeDecodeControl<'_>,body:usize,maximum_work_units:u64,grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>;
 fn recovery_pending(&self)->bool;
 fn recover_pending(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->semio_framework_value::RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>;
 fn is_ready(&self)->bool;
 fn pack_digest(&self)->Option<[u8;32]>;
 fn admit_history_source(&mut self,pack:&[u8],spr:&[u8],output:&mut Option<WindowConfigHistorySource>,native:&mut NativeDecodeControl<'_>)->NativeConstructionStepOutcome<bool,OriginalReceivingPrimary>;
 fn take_genesis_into(&mut self,pack:&[u8],spr:&[u8],output:&mut Option<P>,native:&dyn NativeDecodeCloseControl,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>;
 fn close_demands(&self,pack:&[u8],spr:&[u8],native:&dyn NativeDecodeCloseControl,body:usize)->Result<RetirementDemand,OriginalArtifactPairFailure>;
 fn close_step(&mut self,pack:&[u8],spr:&[u8],native:&mut dyn NativeDecodeCloseControl,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkPoll<RetainedCloneStep,OriginalArtifactPairFailure>;
 fn terminal_is_empty(&self)->bool;
 fn allocation_bytes(&self)->usize;
}
impl<P:OriginalArtifactPackReceiving> WindowConfigNativePairReceiving<P> for OriginalArtifactPairReceiving<P>{
 fn demands(&self,p:&[u8],s:&[u8],n:&dyn NativeDecodeCloseControl,b:usize)->Result<RetirementDemand,OriginalArtifactPairFailure>{self.demands(p,s,n,b)}
 fn step(&mut self,p:&[u8],s:&[u8],n:&mut NativeDecodeControl<'_>,b:usize,e:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,OriginalArtifactPairFailure>{self.step(p,s,n,b,e)}
 fn nested_work(&self,p:&[u8],b:usize,w:u64)->Result<Option<(u64,usize)>,OriginalArtifactPairFailure>{self.nested_work(p,b,w)}
 fn step_nested(&mut self,p:&[u8],n:&mut NativeDecodeControl<'_>,b:usize,w:u64,g:RetainedCloneGrant)->semio_framework_value::RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{self.step_nested(p,n,b,w,g)}
 fn recovery_pending(&self)->bool{self.recovery_pending()}
 fn recover_pending(&mut self,c:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->semio_framework_value::RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{self.recover_pending(c)}
 fn is_ready(&self)->bool{self.is_ready()}fn pack_digest(&self)->Option<[u8;32]>{self.pack_digest()}
 fn admit_history_source(&mut self,p:&[u8],s:&[u8],o:&mut Option<WindowConfigHistorySource>,n:&mut NativeDecodeControl<'_>)->NativeConstructionStepOutcome<bool,OriginalReceivingPrimary>{match self.admit_history_source(p,s,o,n){Ok(turn)=>NativeConstructionStepOutcome{result:Some(turn.result.map_err(|failure|{let mut receiving=failure.receiving;receiving.allocation_refusal=failure.child;receiving.work_refusal=failure.work_refusal;receiving})),receipt_refusal:None,progress:turn.progress,work:turn.work},Err(primary)=>NativeConstructionStepOutcome{result:Some(Err(primary)),receipt_refusal:None,progress:Default::default(),work:0}}}
 fn take_genesis_into(&mut self,p:&[u8],s:&[u8],o:&mut Option<P>,n:&dyn NativeDecodeCloseControl,g:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{self.take_genesis_into(p,s,o,n,g)}
 fn close_demands(&self,p:&[u8],s:&[u8],n:&dyn NativeDecodeCloseControl,b:usize)->Result<RetirementDemand,OriginalArtifactPairFailure>{self.close_demands(p,s,n,b)}
 fn close_step(&mut self,p:&[u8],s:&[u8],n:&mut dyn NativeDecodeCloseControl,e:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkPoll<RetainedCloneStep,OriginalArtifactPairFailure>{self.close_step(p,s,n,e)}
 fn terminal_is_empty(&self)->bool{self.terminal_is_empty()}fn allocation_bytes(&self)->usize{std::mem::size_of::<Self>()}
}
/// 📏️ The vocabulary quotes its actual concrete receiver Box before the original mounted caller admits it.
pub fn window_config_native_pair_demands<P:OriginalArtifactPackReceiving>()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<WindowPairAdmission<P>>()+2*std::mem::size_of::<Box<WindowPairAdmission<P>>>()+std::mem::size_of::<Box<dyn WindowConfigNativePairReceiving<P>>>(),capacity_bytes:std::mem::size_of::<WindowPairAdmission<P>>(),depth:1,..Default::default()}}
/// 📥️ Both original input allocations stay borrowed by the one real native pair, including every refused receipt.
pub fn admit_window_config_native_pair<P:OriginalArtifactPackReceiving+'static>(pack:&[u8],spr:&[u8],pack_limits:protocol::PackLimits,history_limits:semio_os_store_codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits,native:&mut NativeDecodeControl<'_>,grant:RetainedCloneGrant,output:&mut Option<Box<dyn WindowConfigNativePairReceiving<P>>>)->Result<RetainedCloneProgress,OriginalArtifactPairFailure>{let d=window_config_native_pair_demands::<P>();if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Ok(Default::default())}if output.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original Window Pack receiver destination occupied").into())}let receiver=WindowPairAdmission::new(pack,spr,pack_limits,history_limits,native)?;*output=Some(Box::new(receiver));Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()})}
