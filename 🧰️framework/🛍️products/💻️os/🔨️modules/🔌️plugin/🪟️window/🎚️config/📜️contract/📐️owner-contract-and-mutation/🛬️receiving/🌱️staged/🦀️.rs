//! 🌱️ A Window pair retains its native receiver while its final allocation is initialized.
use semio_framework_value_native_decoding_loan::NativeDecodeCloseControl;
use super::*;
use semio_os_store_codec_registry::native_snapshot::{OriginalArtifactPairBirth,OriginalArtifactHistoryReadLimits};
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll};

pub(super) struct WindowPairAdmission<P:OriginalArtifactPackReceiving>{birth:OriginalArtifactPairBirth<P>,pair:Option<Box<OriginalArtifactPairReceiving<P>>>}
impl<P:OriginalArtifactPackReceiving> WindowPairAdmission<P>{
 pub(super) fn new(pack:&[u8],spr:&[u8],limits:protocol::PackLimits,history:OriginalArtifactHistoryReadLimits,native:&NativeDecodeControl<'_>)->Result<Self,OriginalArtifactPairFailure>{Ok(Self{birth:OriginalArtifactPairBirth::new(pack,spr,limits,history,native)?,pair:None})}
 fn missing()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"original Window pair is not yet admitted")}
}
impl<P:OriginalArtifactPackReceiving+'static> WindowConfigNativePairReceiving<P> for WindowPairAdmission<P>{
 fn demands(&self,p:&[u8],s:&[u8],n:&dyn NativeDecodeCloseControl,b:usize)->Result<RetirementDemand,OriginalArtifactPairFailure>{match self.pair.as_ref(){Some(pair)=>pair.demands(p,s,n,b),None=>self.birth.demands(p,s,n,b).map_err(Into::into)}}
 fn step(&mut self,p:&[u8],s:&[u8],n:&mut NativeDecodeControl<'_>,b:usize,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,OriginalArtifactPairFailure>{match self.pair.as_mut(){Some(pair)=>pair.step(p,s,n,b,e),None=>self.birth.step(p,s,n,b,&mut self.pair,e)}}
 fn nested_work(&self,p:&[u8],b:usize,w:u64)->Result<Option<(u64,usize)>,OriginalArtifactPairFailure>{match self.pair.as_ref(){Some(pair)=>pair.nested_work(p,b,w),None=>Ok(None)}}
 fn step_nested(&mut self,p:&[u8],n:&mut NativeDecodeControl<'_>,b:usize,w:u64,g:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{match self.pair.as_mut(){Some(pair)=>pair.step_nested(p,n,b,w,g),None=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(Default::default()),work:0})}}
 fn recovery_pending(&self)->bool{self.pair.as_ref().is_some_and(|pair|pair.recovery_pending())}
 fn recover_pending(&mut self,c:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkPoll<RetainedCloneProgress,OriginalReceivingPrimary>{match self.pair.as_mut(){Some(pair)=>pair.recover_pending(c),None=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(Default::default()),work:0})}}
 fn is_ready(&self)->bool{self.pair.as_ref().is_some_and(|pair|pair.is_ready())}
 fn pack_digest(&self)->Option<[u8;32]>{self.pair.as_ref().and_then(|pair|pair.pack_digest())}
 fn admit_history_source(&mut self,p:&[u8],s:&[u8],o:&mut Option<WindowConfigHistorySource>,n:&mut NativeDecodeControl<'_>)->NativeConstructionStepOutcome<bool,OriginalReceivingPrimary>{match self.pair.as_mut(){Some(pair)=>WindowConfigNativePairReceiving::admit_history_source(&mut **pair,p,s,o,n),None=>NativeConstructionStepOutcome{result:Some(Err(Self::missing().into())),receipt_refusal:None,progress:Default::default(),work:0}}}
 fn take_genesis_into(&mut self,p:&[u8],s:&[u8],o:&mut Option<P>,n:&dyn NativeDecodeCloseControl,g:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{self.pair.as_mut().ok_or_else(Self::missing)?.take_genesis_into(p,s,o,n,g)}
 fn close_demands(&self,p:&[u8],s:&[u8],n:&dyn NativeDecodeCloseControl,b:usize)->Result<RetirementDemand,OriginalArtifactPairFailure>{match self.pair.as_ref(){Some(pair)=>{let d=pair.close_demands(p,s,n,b)?;if pair.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<Box<OriginalArtifactPairReceiving<P>>>>(),release_bytes:std::mem::size_of::<OriginalArtifactPairReceiving<P>>(),depth:1,..Default::default()})}else{Ok(d)}},None=>self.birth.close_demands(p,s,n).map_err(Into::into)}}
 fn close_step(&mut self,p:&[u8],s:&[u8],n:&mut dyn NativeDecodeCloseControl,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneStep,OriginalArtifactPairFailure>{
  if let Some(pair)=self.pair.as_mut(){
   if !pair.terminal_is_empty(){return pair.close_step(p,s,n,e)}
   let result=(||{let d=self.close_demands(p,s,n,e.grant().maximum_copy_bytes)?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(e.grant(),d)||e.maximum_work_units()==0{return Ok(RetainedCloneStep::Progress(Default::default()))}if !e.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}drop(self.pair.take());Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))})();
   return RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:e.performed_work()});
  }
  let turn=self.birth.close_step(p,s,n,e);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(RetainedCloneStep::Progress).map_err(Into::into),work:turn.work})
 }
 fn terminal_is_empty(&self)->bool{self.pair.is_none()&&self.birth.terminal_is_empty()}
 fn allocation_bytes(&self)->usize{std::mem::size_of::<Self>()}
}
