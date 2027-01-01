//! 🎯️ Source-bound cancellation of one exact actor request, including queued effects.
use super::{RequestCancellationIdentity,RequestRegistry,Slot,SlotEntry};
use semio_framework::kernel::Effect;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementPollExit,ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;

pub(super) fn request_id(effect:&Effect)->Option<u64>{match effect{Effect::BlobWrite{req,..}|Effect::BlobLoad{req,..}|Effect::CurrentByteRange{req,..}|Effect::InvokeExtension{req,..}|Effect::LinkResolve{req,..}=>Some(req.0),_=>None}}

impl RequestRegistry {
    /// 📏️ Quotes the exact next marked request cancellation action.
    pub fn cancel_retained_exact_demand(&self,identity:&RequestCancellationIdentity,drained:bool,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
        use semio_framework_value::RetirementDemand;
        let fixed=|copy_bytes|RetirementDemand{copy_bytes,depth:1,..Default::default()};
        if drained{return Ok(Default::default())}
        let Ok(inner)=self.inner.try_borrow() else{return Ok(Default::default())};
        if inner.identity != identity.registry || self.instance != identity.instance { return Err(ValueError::invariant("request cancellation changed registry or actor")); }
        let Some(entry)=inner.get(identity.id)else{return Ok(fixed(std::mem::size_of::<bool>()))};
        if entry.instance!=self.instance{return Err(ValueError::invariant("request cancellation changed actor"))}
        let Slot::Shared{sender,partial,cancel_partial,cancel_effect,queue_scan,queue_limit}=&entry.value else{return Err(ValueError::invariant("request cancellation lost its shared slot"))};
        match sender.matches_cancellation(*identity) { Some(true) => {}, Some(false) => return Err(ValueError::invariant("request cancellation changed reply identity")), None => return Ok(Default::default()) }
        if let Some(owner)=cancel_effect.as_ref(){if owner.terminal_is_empty(){return Ok(fixed(std::mem::size_of::<Option<ControlledRetirement<Effect>>>()))}return owner.selected_demand(body)}
        if let Some(owner)=cancel_partial.as_ref(){if owner.terminal_is_empty(){return Ok(fixed(std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>()))}return owner.selected_demand(body)}
        if partial.capacity()!=0{return Ok(fixed(std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>()+std::mem::size_of::<Vec<u8>>()))}
        if queue_limit.is_some_and(|limit| inner.outbound_before(*queue_scan,limit).is_none()){return Ok(fixed(std::mem::size_of::<Option<SlotEntry>>()+3*std::mem::size_of::<bool>()+std::mem::size_of::<Option<std::task::Waker>>()))}
        Ok(fixed(std::mem::size_of::<Option<(u32,Effect)>>()+std::mem::size_of::<Option<ControlledRetirement<Effect>>>()+std::mem::size_of::<u128>()+std::mem::size_of::<Option<u128>>()))
    }

    /// ♻️ Advances exact queued-effect and in-slot response retirement under the marked Source.
    pub fn cancel_retained_exact(&self,identity:&RequestCancellationIdentity,drained:&mut bool,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if *drained{return Ok(RetainedCloneStep::Complete(Default::default()))}
        if effect.work_source_turn().map(|turn|turn.issuer())!=Some(identity.issuer){return Err(ValueError::invariant("request cancellation changed Source"))}
        let grant=effect.grant();let Ok(mut inner)=self.inner.try_borrow_mut() else{return Ok(RetainedCloneStep::Progress(Default::default()))};
        if inner.identity != identity.registry || self.instance != identity.instance { return Err(ValueError::invariant("request cancellation changed registry or actor")); }
        let Some(entry)=inner.get_mut(identity.id) else {let bytes=std::mem::size_of::<bool>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?==0||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*drained=true;return Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))};
        if entry.instance!=self.instance{return Err(ValueError::invariant("request cancellation changed actor"))}
        let Slot::Shared{sender,partial,cancel_partial,cancel_effect,queue_scan,queue_limit}=&mut entry.value else{return Err(ValueError::invariant("request cancellation lost its shared slot"))};
        match sender.matches_cancellation(*identity) { Some(true) => {}, Some(false) => return Err(ValueError::invariant("request cancellation changed reply identity")), None => return Ok(RetainedCloneStep::Progress(Default::default())) }
        if cancel_effect.as_ref().is_some_and(|owner|owner.terminal_is_empty()) {let bytes=std::mem::size_of::<Option<ControlledRetirement<Effect>>>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?==0||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*cancel_effect=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}
        if let Some(owner)=cancel_effect.as_mut(){return match RetirementPollExit::resume(owner.step(grant.maximum_copy_bytes,effect)){Ok(step)=>Ok(RetainedCloneStep::Progress(step.progress())),Err(RetirementPollExit::Pending(_))=>Ok(RetainedCloneStep::Progress(Default::default())),Err(RetirementPollExit::Failed(error))=>Err(error.into_value_error())}}
        if cancel_partial.as_ref().is_some_and(|owner|owner.terminal_is_empty()) {let bytes=std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?==0||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*cancel_partial=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}
        if let Some(owner)=cancel_partial.as_mut(){return match RetirementPollExit::resume(owner.step(grant.maximum_copy_bytes,effect)){Ok(step)=>Ok(RetainedCloneStep::Progress(step.progress())),Err(RetirementPollExit::Pending(_))=>Ok(RetainedCloneStep::Progress(Default::default())),Err(RetirementPollExit::Failed(error))=>Err(error.into_value_error())}}
        if partial.capacity()!=0 {let bytes=std::mem::size_of::<Option<ControlledRetirement<Vec<u8>>>>()+std::mem::size_of::<Vec<u8>>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?==0||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*cancel_partial=Some(ControlledRetirement::retain(std::mem::take(partial)));return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}
        let scan=*queue_scan;let limit=*queue_limit;
        let next=limit.and_then(|limit|inner.outbound_before(scan,limit));
        let terminal=limit.is_some() && next.is_none();
        let bytes=if terminal{std::mem::size_of::<Option<SlotEntry>>()+3*std::mem::size_of::<bool>()+std::mem::size_of::<Option<std::task::Waker>>()}else{std::mem::size_of::<Option<(u32,Effect)>>()+std::mem::size_of::<Option<ControlledRetirement<Effect>>>()+std::mem::size_of::<u128>()+std::mem::size_of::<Option<u128>>()};
        let work=16;
        if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||effect.remaining_work_units()?<work||!effect.performed(work)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
        if let Some(limit)=limit {
            if let Some(index)=next {
                let queued=inner.outbound.get(index).unwrap();let next_scan=queued.sequence.checked_add(1).ok_or_else(||ValueError::invariant("request queue position overflow"))?;
                let matching=queued.value.as_ref().is_some_and(|(instance,outbound)|*instance==self.instance&&request_id(outbound)==Some(identity.id));
                if matching {let (_,original)=inner.outbound.get_mut(index).unwrap().value.take().unwrap();let Slot::Shared{cancel_effect,queue_scan,..}=&mut inner.get_mut(identity.id).unwrap().value else{unreachable!()};*cancel_effect=Some(ControlledRetirement::retain(original));*queue_scan=limit;} else {let Slot::Shared{queue_scan,..}=&mut inner.get_mut(identity.id).unwrap().value else{unreachable!()};*queue_scan=next_scan;}
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
            }
        } else {
            let start=inner.outbound.front().map_or(inner.outbound_next,|entry|entry.sequence);let end=inner.outbound_next;
            let Slot::Shared{queue_scan,queue_limit,..}=&mut inner.get_mut(identity.id).unwrap().value else{unreachable!()};*queue_scan=start;*queue_limit=Some(end);
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
        }
        let Slot::Shared{sender,..}=&mut inner.get_mut(identity.id).unwrap().value else{unreachable!()};
        match sender.finish_cancellation(*identity) { Some(true) => {}, Some(false) => return Err(ValueError::invariant("request cancellation changed reply identity")), None => return Ok(RetainedCloneStep::Progress(Default::default())) }
        let entry=inner.take(identity.id);*drained=true;drop(inner);drop(entry);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
    }
}
