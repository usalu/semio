//! 🎯️ Source-bound cancellation of one exact actor request, including queued effects.
use super::{RequestCancellationIdentity,RequestRegistry,Slot};
use semio_framework::kernel::Effect;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementPollExit,ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;

pub(super) fn request_id(effect:&Effect)->Option<u64>{match effect{Effect::BlobWrite{req,..}|Effect::BlobLoad{req,..}|Effect::InvokeExtension{req,..}=>Some(req.0),_=>None}}

impl RequestRegistry {
    /// 📏️ Quotes the exact next marked request cancellation action.
    pub fn cancel_retained_exact_demand(&self,identity:&RequestCancellationIdentity,drained:bool,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
        use semio_framework_value::RetirementDemand;
        let fixed=|copy_bytes|RetirementDemand{copy_bytes,depth:1,..Default::default()};
        if drained{return Ok(Default::default())}
        let inner=self.inner.try_borrow().map_err(|_|ValueError::invariant("request cancellation authority is borrowed"))?;
        let Some(entry)=inner.get(identity.id)else{return Ok(fixed(std::mem::size_of::<bool>()))};
        if entry.instance!=self.instance{return Err(ValueError::invariant("request cancellation changed actor"))}
        let Slot::Shared{sender,partial,cancel_partial,cancel_effect,..}=&entry.value else{return Err(ValueError::invariant("request cancellation lost its shared slot"))};
        if !sender.matches_cancellation(*identity)||sender.cancellation_requested()!=Some(Some(identity.issuer)){return Err(ValueError::invariant("request cancellation changed reply identity"))}
        if let Some(owner)=cancel_effect.as_ref(){if owner.terminal_is_empty(){return Ok(fixed(std::mem::size_of::<Option<ControlledRetirement<Effect>>>()))}return owner.selected_demand(body)}
        if let Some(owner)=cancel_partial.as_ref(){if owner.terminal_is_empty(){return Ok(fixed(std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>()))}return owner.selected_demand(body)}
        if partial.capacity()!=0{return Ok(fixed(std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>()+std::mem::size_of::<Vec<u8>>()))}
        Ok(fixed(std::mem::size_of::<Option<(u32,Effect)>>()+std::mem::size_of::<Option<ControlledRetirement<Effect>>>()+2*std::mem::size_of::<usize>()))
    }

    /// ♻️ Advances exact queued-effect and in-slot response retirement under the marked Source.
    pub fn cancel_retained_exact(&self,identity:&RequestCancellationIdentity,drained:&mut bool,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if *drained{return Ok(RetainedCloneStep::Complete(Default::default()))}
        if effect.work_source_turn().map(|turn|turn.issuer())!=Some(identity.issuer){return Err(ValueError::invariant("request cancellation changed Source"))}
        let grant=effect.grant();let Ok(mut inner)=self.inner.try_borrow_mut() else{return Ok(RetainedCloneStep::Progress(Default::default()))};
        let Some(entry)=inner.get_mut(identity.id) else {let bytes=std::mem::size_of::<bool>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?==0||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*drained=true;return Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))};
        if entry.instance!=self.instance{return Err(ValueError::invariant("request cancellation changed actor"))}
        let Slot::Shared{sender,partial,cancel_partial,cancel_effect,queue_scan,queue_version}=&mut entry.value else{return Err(ValueError::invariant("request cancellation lost its shared slot"))};
        if !sender.matches_cancellation(*identity)||sender.cancellation_requested()!=Some(Some(identity.issuer)){return Err(ValueError::invariant("request cancellation changed reply identity"))}
        if cancel_effect.as_ref().is_some_and(|owner|owner.terminal_is_empty()) {let bytes=std::mem::size_of::<Option<ControlledRetirement<Effect>>>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?==0||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*cancel_effect=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}
        if let Some(owner)=cancel_effect.as_mut(){return match RetirementPollExit::resume(owner.step(grant.maximum_copy_bytes,effect)){Ok(step)=>Ok(RetainedCloneStep::Progress(step.progress())),Err(RetirementPollExit::Pending(_))=>Ok(RetainedCloneStep::Progress(Default::default())),Err(RetirementPollExit::Failed(error))=>Err(error.into_value_error())}}
        if cancel_partial.as_ref().is_some_and(|owner|owner.terminal_is_empty()) {let bytes=std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?==0||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*cancel_partial=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}
        if let Some(owner)=cancel_partial.as_mut(){return match RetirementPollExit::resume(owner.step(grant.maximum_copy_bytes,effect)){Ok(step)=>Ok(RetainedCloneStep::Progress(step.progress())),Err(RetirementPollExit::Pending(_))=>Ok(RetainedCloneStep::Progress(Default::default())),Err(RetirementPollExit::Failed(error))=>Err(error.into_value_error())}}
        if partial.capacity()!=0 {let bytes=std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>()+std::mem::size_of::<Vec<u8>>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?==0||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*cancel_partial=Some(ControlledRetirement::retain(std::mem::take(partial)));return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}
        let scan=*queue_scan;let version=*queue_version;let epoch=inner.outbound_epoch;
        let bytes=std::mem::size_of::<Option<(u32,Effect)>>()+std::mem::size_of::<Option<ControlledRetirement<Effect>>>()+2*std::mem::size_of::<usize>();
        if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?==0||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
        if version!=epoch {let Slot::Shared{queue_scan,queue_version,..}=&mut inner.get_mut(identity.id).unwrap().value else{unreachable!()};*queue_scan=0;*queue_version=epoch;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}
        if scan<inner.outbound.len(){
            let matching=inner.outbound.get(scan).and_then(Option::as_ref).is_some_and(|(instance,outbound)|*instance==self.instance&&request_id(outbound)==Some(identity.id));
            if matching {let (_,original)=inner.outbound.get_mut(scan).unwrap().take().unwrap();inner.outbound_epoch=inner.outbound_epoch.wrapping_add(1);let Slot::Shared{cancel_effect,..}=&mut inner.get_mut(identity.id).unwrap().value else{unreachable!()};*cancel_effect=Some(ControlledRetirement::retain(original));} else {let Slot::Shared{queue_scan,..}=&mut inner.get_mut(identity.id).unwrap().value else{unreachable!()};*queue_scan+=1;}
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
        }
        drop(inner.take(identity.id));*drained=true;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
    }
}
