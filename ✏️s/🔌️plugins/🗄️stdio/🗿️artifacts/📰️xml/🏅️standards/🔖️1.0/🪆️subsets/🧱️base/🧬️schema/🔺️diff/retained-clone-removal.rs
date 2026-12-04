//! 🪡 One original-source owner for cloned XML children and retained removal.
use super::{XmlNode,retained_children_clone::RetainedXmlChildrenClone,retained_splice::RetainedXmlChildRemoval};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalConstructionAcceptStatus,OriginalConstructionActionIdentity,OriginalConstructionCompletion,OriginalConstructionLoan,OriginalWorkActionIdentity,OriginalWorkActionProof,OriginalWorkBindingIdentity,OriginalWorkBorrow,RetainedCloneRef,retained_clone_grant_admits}};
use std::mem::{ManuallyDrop,size_of};

/// 📦 Owns a completed native clone, its stable pre-admitted target slot and optional removal.
pub struct RetainedXmlCloneRemoval{clone:ManuallyDrop<Option<RetainedXmlChildrenClone>>,slot:ManuallyDrop<Option<Box<Option<Vec<XmlNode>>>>>,removal:ManuallyDrop<Option<RetainedXmlChildRemoval>>,seat_receipt:Option<SeatReceipt>}
struct SeatReceipt{construction:OriginalConstructionActionIdentity,work:OriginalWorkActionIdentity,binding:OriginalWorkBindingIdentity}
impl Drop for RetainedXmlCloneRemoval{
    fn drop(&mut self){let empty=self.clone.is_none()&&self.slot.is_none()&&self.removal.is_none();assert!(std::thread::panicking()||empty,"XML clone removal requires paid handback");if empty{unsafe{ManuallyDrop::drop(&mut self.clone);ManuallyDrop::drop(&mut self.slot);ManuallyDrop::drop(&mut self.removal);}}}
}
impl RetainedXmlCloneRemoval{
    /// 📏 Quotes movement of the terminal clone and already admitted empty stable slot.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<RetainedXmlChildrenClone>>()+size_of::<Option<Box<Option<Vec<XmlNode>>>>>(),depth:1,..Default::default()}}
    /// 🎟️ Takes only a completed original clone and vacant stable target.
    pub fn receive(parent:RetainedCloneRef<'_,XmlNode>,clone:&mut Option<RetainedXmlChildrenClone>,slot:&mut Option<Box<Option<Vec<XmlNode>>>>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_some()||clone.is_none()||slot.as_ref().is_none_or(|slot|slot.is_some()){return Err(ValueError::invariant("XML clone removal inputs unavailable"));}
            let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}let original=clone.as_ref().expect("checked XML clone");if !original.matches_original(parent,effect)?||!original.handback_ready(){return Err(ValueError::invariant("XML clone removal requires its completed original clone"));}
            if !effect.performed(1)?{return Ok(None);}*output=Some(Self{clone:ManuallyDrop::new(clone.take()),slot:ManuallyDrop::new(slot.take()),removal:ManuallyDrop::new(None),seat_receipt:None});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📏 Quotes transfer of the private clone into its stable boxed slot.
    pub fn seat_demand()->RetirementDemand{let mut demand=RetainedXmlChildrenClone::output_demand();demand.copy_bytes+=size_of::<Option<SeatReceipt>>();demand}
    /// 📥 Seats the actual native clone after its capture reply has been settled by the caller.
    pub fn seat(&mut self,parent:RetainedCloneRef<'_,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if self.seat_receipt.is_some(){return Err(ValueError::invariant("XML clone seat already has a physical receipt"));}
            let clone=self.clone.as_mut().ok_or_else(||ValueError::invariant("XML clone owner absent"))?;let slot=self.slot.as_mut().ok_or_else(||ValueError::invariant("XML clone slot absent"))?;
            let construction=effect.construction_action().ok_or_else(||ValueError::invariant("XML clone seat requires its original construction action"))?;
            let work=effect.work_identity().action_identity();let binding=OriginalWorkBindingIdentity::from_effect(effect);
            let demand=Self::seat_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<3{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}if !clone.matches_original(parent,effect)?{return Err(ValueError::invariant("XML clone parent changed"));}
            let Some(mut progress)=clone.take_output(slot.as_mut(),effect).result? else{return Ok(None);};
            if !effect.performed(1)?{return Err(ValueError::invariant("XML clone seat receipt placement exceeded Work"));}
            self.seat_receipt=Some(SeatReceipt{construction,work,binding});progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<Option<SeatReceipt>>()).ok_or_else(||ValueError::invariant("XML clone seat receipt extent overflow"))?;Ok(Some(progress))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📏 Quotes the real retained removal birth.
    pub fn removal_birth_demand()->RetirementDemand{RetainedXmlChildRemoval::birth_demand()}
    /// 🎯 Starts a physical removal only on this clone's original element.
    pub fn begin_removal(&mut self,parent:RetainedCloneRef<'_,XmlNode>,index:usize,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let demand=Self::removal_birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<4{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            let receipt=self.seat_receipt.as_ref().ok_or_else(||ValueError::invariant("XML clone seat receipt absent"))?;
            if !completion.is_published()||completion.status()!=Some(OriginalConstructionAcceptStatus::Accepted)||completion.action_identity()!=Some(receipt.construction)||completion.work_binding()!=Some(receipt.binding)||!loan.validates_completion(completion)?||!proof.is_finished()||proof.action_identity()!=receipt.work||work.binding_identity()?!=receipt.binding||!work.validates_finished(proof,proof.actual_work())?{return Err(ValueError::invariant("XML clone seat receipt was not accepted"));}
            let clone=self.clone.as_ref().ok_or_else(||ValueError::invariant("XML clone owner absent"))?;let target=self.slot.as_mut().and_then(|slot|slot.as_mut().as_mut()).ok_or_else(||ValueError::invariant("XML clone not seated"))?;
            if !effect.performed(1)?{return Ok(None);}if !clone.matches_original(parent,effect)?{return Err(ValueError::invariant("XML clone parent changed"));}
            RetainedXmlChildRemoval::receive(parent,target,index,&mut self.removal,effect).result
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ✅ Reports when the physical removal has completed privately.
    pub fn removal_ready(&self)->bool{self.removal.as_ref().is_some_and(RetainedXmlChildRemoval::ready)}
    /// 🧷 Reports whether a removal remains resident, including rollback.
    pub fn removal_active(&self)->bool{self.removal.is_some()}
    /// ⏭️ Drives one real removal action on the stable cloned vector.
    pub fn advance(&mut self,parent:RetainedCloneRef<'_,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let Some(target)=self.slot.as_mut().and_then(|slot|slot.as_mut().as_mut()) else{return RetainedWorkOutcome{result:Err(ValueError::invariant("XML clone not seated")),work:0};};
        let Some(removal)=self.removal.as_mut() else{return RetainedWorkOutcome{result:Err(ValueError::invariant("XML removal absent")),work:0};};removal.advance(parent,target,effect)
    }
    /// 📤 Hands the physically removed unpublished node to its retirement owner.
    pub fn finish_removal(&mut self,parent:RetainedCloneRef<'_,XmlNode>,removed:&mut Option<XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let Some(target)=self.slot.as_mut().and_then(|slot|slot.as_mut().as_mut()) else{return RetainedWorkOutcome{result:Err(ValueError::invariant("XML clone not seated")),work:0};};RetainedXmlChildRemoval::finish(&mut self.removal,parent,target,removed,effect)
    }
    /// ♻️ Reverses one real removal action before handback.
    pub fn cancel_removal(&mut self,parent:RetainedCloneRef<'_,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let Some(target)=self.slot.as_mut().and_then(|slot|slot.as_mut().as_mut()) else{return RetainedWorkOutcome{result:Err(ValueError::invariant("XML clone not seated")),work:0};};RetainedXmlChildRemoval::cancel(&mut self.removal,parent,target,effect)
    }
    /// 📏 Quotes return of the original clone owner and stable boxed target.
    pub fn handback_demand()->RetirementDemand{Self::birth_demand()}
    /// 📤 Returns both owners only after the removal has completed or rolled back.
    pub fn handback(owner:&mut Option<Self>,parent:RetainedCloneRef<'_,XmlNode>,clone:&mut Option<RetainedXmlChildrenClone>,slot:&mut Option<Box<Option<Vec<XmlNode>>>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let Some(current)=owner.as_ref() else{return Ok(None);};if current.removal.is_some()||clone.is_some()||slot.is_some(){return Err(ValueError::invariant("XML clone removal handback unavailable"));}
            let demand=Self::handback_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}if !current.clone.as_ref().ok_or_else(||ValueError::invariant("XML clone owner absent"))?.matches_original(parent,effect)?{return Err(ValueError::invariant("XML clone parent changed"));}
            if !effect.performed(1)?{return Ok(None);}let mut current=owner.take().expect("checked XML clone removal");*clone=current.clone.take();*slot=current.slot.take();
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
