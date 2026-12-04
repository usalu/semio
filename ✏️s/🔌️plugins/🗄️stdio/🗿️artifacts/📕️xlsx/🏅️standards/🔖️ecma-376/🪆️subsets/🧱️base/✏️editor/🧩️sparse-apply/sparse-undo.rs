//! ↩️ Versioned physical worksheet removal on a private post.
use super::OriginalWorksheetRead;
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::sparse_swap::{project_worksheet_parent,worksheet_parent_demand,worksheet_parent_work_demand,WorksheetChildrenSwap,WorksheetChildrenTarget};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalConstructionAcceptStatus,OriginalConstructionActionIdentity,OriginalConstructionCompletion,OriginalConstructionLoan,OriginalSourceTurnIssuerIdentity,OriginalWorkActionIdentity,OriginalWorkActionProof,OriginalWorkBindingIdentity,OriginalWorkBorrow,RetainedCloneRef,retained_clone_grant_admits}};
use semio_plugin::retained_command::__job::StepContext;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::retained_parts::{RetainedXmlChildRemoval,RetainedXmlChildrenClone,RetainedXmlCloneRemoval},snapshot::XlsxSnapshot,vocabulary::revision::XmlNode};
use std::mem::{ManuallyDrop,size_of};

/// 📏 Quotes the source projection and the native clone/removal ownership handoff.
pub fn removal_birth_demand()->Result<RetirementDemand,ValueError>{
    let mut demand=RetainedXmlCloneRemoval::birth_demand();demand.copy_bytes=demand.copy_bytes.checked_add(worksheet_parent_demand().copy_bytes).ok_or_else(||ValueError::invariant("worksheet removal birth extent overflow"))?;demand.depth=demand.depth.max(worksheet_parent_demand().depth);Ok(demand)
}
/// ⛽ Quotes parent projection and native removal-owner placement.
pub fn removal_birth_work()->u64{worksheet_parent_work_demand()+2}
/// 🌱 Transfers a completed, source-checked clone and its pre-admitted stable slot into the native removal owner.
pub fn receive_removal(original:RetainedCloneRef<'_,XlsxSnapshot>,target:WorksheetChildrenTarget,clone:&mut Option<RetainedXmlChildrenClone>,slot:&mut Option<Box<Option<Vec<XmlNode>>>>,output:&mut Option<RetainedXmlCloneRemoval>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
    let before=effect.performed_work();let result=(||{
        if output.is_some()||clone.is_none()||slot.is_none(){return Err(ValueError::invariant("worksheet removal inputs unavailable"));}
        let demand=removal_birth_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<removal_birth_work(){return Ok(None);}
        let Some(parent)=project_worksheet_parent(original,target,effect).result? else{return Ok(None);};
        let Some(mut progress)=RetainedXmlCloneRemoval::receive(parent,clone,slot,output,effect).result? else{return Ok(None);};
        progress.copied_bytes=progress.copied_bytes.checked_add(worksheet_parent_demand().copy_bytes).ok_or_else(||ValueError::invariant("worksheet removal birth receipt overflow"))?;Ok(Some(progress))
    })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}

struct Receipt{construction:OriginalConstructionActionIdentity,work:OriginalWorkActionIdentity,binding:OriginalWorkBindingIdentity}
/// 📦 Owns a private post and a seated original clone throughout sparse worksheet removal.
pub struct WorksheetSparseUndo{issuer:OriginalSourceTurnIssuerIdentity,lease:(usize,u16,u64),original:(u64,usize,usize,usize),parent:(u64,usize,usize,usize),target:WorksheetChildrenTarget,index:usize,phase:u8,pending:Option<Receipt>,read:ManuallyDrop<Option<OriginalWorksheetRead>>,post:ManuallyDrop<Option<Box<XlsxSnapshot>>>,removal:ManuallyDrop<Option<RetainedXmlCloneRemoval>>,clone:ManuallyDrop<Option<RetainedXmlChildrenClone>>,slot:ManuallyDrop<Option<Box<Option<Vec<XmlNode>>>>>,removed:ManuallyDrop<Option<XmlNode>>,swap:ManuallyDrop<Option<WorksheetChildrenSwap>>}
impl Drop for WorksheetSparseUndo{fn drop(&mut self){let empty=self.read.is_none()&&self.post.is_none()&&self.removal.is_none()&&self.clone.is_none()&&self.slot.is_none()&&self.removed.is_none()&&self.swap.is_none();assert!(std::thread::panicking()||empty,"worksheet undo requires paid owner handback");if empty{unsafe{ManuallyDrop::drop(&mut self.read);ManuallyDrop::drop(&mut self.post);ManuallyDrop::drop(&mut self.removal);ManuallyDrop::drop(&mut self.clone);ManuallyDrop::drop(&mut self.slot);ManuallyDrop::drop(&mut self.removed);ManuallyDrop::drop(&mut self.swap);}}}}
/// 📤 All original and staged owners returned after commit or cancellation.
pub struct WorksheetSparseUndoParts{pub committed:bool,pub read:ManuallyDrop<Option<OriginalWorksheetRead>>,pub post:ManuallyDrop<Option<Box<XlsxSnapshot>>>,pub removal:ManuallyDrop<Option<RetainedXmlCloneRemoval>>,pub clone:ManuallyDrop<Option<RetainedXmlChildrenClone>>,pub slot:ManuallyDrop<Option<Box<Option<Vec<XmlNode>>>>>,pub removed:ManuallyDrop<Option<XmlNode>>,pub swap:ManuallyDrop<Option<WorksheetChildrenSwap>>}
impl Drop for WorksheetSparseUndoParts{fn drop(&mut self){let empty=self.read.is_none()&&self.post.is_none()&&self.removal.is_none()&&self.clone.is_none()&&self.slot.is_none()&&self.removed.is_none()&&self.swap.is_none();assert!(std::thread::panicking()||empty,"worksheet undo parts require controlled handback");if empty{unsafe{ManuallyDrop::drop(&mut self.read);ManuallyDrop::drop(&mut self.post);ManuallyDrop::drop(&mut self.removal);ManuallyDrop::drop(&mut self.clone);ManuallyDrop::drop(&mut self.slot);ManuallyDrop::drop(&mut self.removed);ManuallyDrop::drop(&mut self.swap);}}}}
impl WorksheetSparseUndo{
    /// 📏 Quotes fixed owner and incoming private-post transfers.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<OriginalWorksheetRead>>()+size_of::<Option<Box<XlsxSnapshot>>>()+size_of::<Option<RetainedXmlCloneRemoval>>(),depth:1,..Default::default()}}
    /// 🎟️ Binds the exact original snapshot and element to their private post and prepared clone.
    pub fn receive(original:RetainedCloneRef<'_,XlsxSnapshot>,parent:RetainedCloneRef<'_,XmlNode>,target:WorksheetChildrenTarget,index:usize,read:&mut Option<OriginalWorksheetRead>,post:&mut Option<Box<XlsxSnapshot>>,removal:&mut Option<RetainedXmlCloneRemoval>,output:&mut Option<Self>,cx:&StepContext<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{if read.is_none()||post.is_none()||removal.is_none()||output.is_some(){return Err(ValueError::invariant("worksheet undo inputs unavailable"));}
            let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("worksheet undo requires original Source"))?.issuer();let construction=effect.construction_action().ok_or_else(||ValueError::invariant("worksheet undo requires its original construction action"))?;let action=effect.work_identity().action_identity();let binding=OriginalWorkBindingIdentity::from_effect(effect);let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}let source=read.as_ref().expect("checked worksheet read");source.scratch_issuer(cx)?;let lease=source.lease().ok_or_else(||ValueError::invariant("worksheet undo read lease absent"))?;if !source.current()||!std::ptr::eq(source.snapshot(),original.get())||original.source_identity()!=parent.source_identity(){return Err(ValueError::invariant("worksheet undo original sources differ"));}
            if !effect.performed(1)?{return Ok(None);}*output=Some(Self{issuer,lease,original:original.reference_identity(),parent:parent.reference_identity(),target,index,phase:0,pending:Some(Receipt{construction,work:action,binding}),read:ManuallyDrop::new(read.take()),post:ManuallyDrop::new(post.take()),removal:ManuallyDrop::new(removal.take()),clone:ManuallyDrop::new(None),slot:ManuallyDrop::new(None),removed:ManuallyDrop::new(None),swap:ManuallyDrop::new(None)});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    fn check(&self,original:RetainedCloneRef<'_,XlsxSnapshot>,parent:RetainedCloneRef<'_,XmlNode>,cx:&StepContext<'_>,effect:&RetainedAllocationEffect<'_>,live:bool)->Result<(),ValueError>{let turn=effect.work_source_turn().ok_or_else(||ValueError::invariant("worksheet undo requires original Source"))?;let read=self.read.as_ref().ok_or_else(||ValueError::invariant("worksheet undo read absent"))?;read.scratch_issuer(cx)?;if live&&!read.current()||read.lease()!=Some(self.lease)||!std::ptr::eq(read.snapshot(),original.get())||turn.issuer()!=self.issuer||original.reference_identity()!=self.original||parent.reference_identity()!=self.parent{return Err(ValueError::invariant("worksheet undo original source changed"));}Ok(())}
    fn receipt(&self,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof)->Result<OriginalConstructionAcceptStatus,ValueError>{
        let pending=self.pending.as_ref().ok_or_else(||ValueError::invariant("worksheet undo receipt absent"))?;let status=completion.status().ok_or_else(||ValueError::invariant("worksheet undo receipt not settled"))?;
        if !completion.is_published()||completion.action_identity()!=Some(pending.construction)||completion.work_binding()!=Some(pending.binding)||!loan.validates_completion(completion)?||!proof.is_finished()||proof.action_identity()!=pending.work||work.binding_identity()?!=pending.binding||!work.validates_finished(proof,proof.actual_work())?{return Err(ValueError::invariant("worksheet undo receipt changed"));}Ok(status)
    }
    /// 📏 Quotes the selected child action and its resident receipt stamp.
    pub fn demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        let (mut demand,work)=match self.phase{0=>(RetainedXmlCloneRemoval::removal_birth_demand(),4),1=>(RetainedXmlChildRemoval::step_demand(),2),2=>(RetainedXmlChildRemoval::finish_demand(),2),3=>(RetainedXmlCloneRemoval::handback_demand(),2),4=>(WorksheetChildrenSwap::birth_demand(),2),5=>(WorksheetChildrenSwap::swap_demand(),2),_=>return Ok((RetirementDemand::default(),0))};
        demand.copy_bytes=demand.copy_bytes.checked_add(2*size_of::<Option<Receipt>>()+size_of::<u8>()).ok_or_else(||ValueError::invariant("worksheet undo receipt extent overflow"))?;Ok((demand,work+2))
    }
    /// ⏭️ Drives one real removal, owner transfer or worksheet swap after the prior accepted Post.
    pub fn advance(&mut self,original:RetainedCloneRef<'_,XlsxSnapshot>,parent:RetainedCloneRef<'_,XmlNode>,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof,seat_loan:&OriginalConstructionLoan<'_>,seat_completion:&OriginalConstructionCompletion,seat_work:&OriginalWorkBorrow<'_>,seat_proof:&OriginalWorkActionProof,cx:&StepContext<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if self.phase>=6{return Ok(None);}let (demand,work_needed)=self.demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work_needed{return Ok(None);}
            let construction=effect.construction_action().ok_or_else(||ValueError::invariant("worksheet undo needs its original construction action"))?;let action=effect.work_identity().action_identity();let binding=OriginalWorkBindingIdentity::from_effect(effect);
            if !effect.performed(1)?{return Ok(None);}self.check(original,parent,cx,effect,true)?;if self.receipt(loan,completion,work,proof)?!=OriginalConstructionAcceptStatus::Accepted{return Err(ValueError::invariant("worksheet undo prior Post was refused"));}
            let outcome=match self.phase{
                0=>self.removal.as_mut().ok_or_else(||ValueError::invariant("worksheet clone removal absent"))?.begin_removal(parent,self.index,seat_loan,seat_completion,seat_work,seat_proof,effect),
                1=>self.removal.as_mut().ok_or_else(||ValueError::invariant("worksheet clone removal absent"))?.advance(parent,effect),
                2=>self.removal.as_mut().ok_or_else(||ValueError::invariant("worksheet clone removal absent"))?.finish_removal(parent,&mut self.removed,effect),
                3=>RetainedXmlCloneRemoval::handback(&mut self.removal,parent,&mut self.clone,&mut self.slot,effect),
                4=>WorksheetChildrenSwap::receive(original,parent,self.post.as_mut().ok_or_else(||ValueError::invariant("worksheet private post absent"))?.as_mut(),self.target,self.slot.as_mut().ok_or_else(||ValueError::invariant("worksheet private slot absent"))?.as_mut(),&mut self.swap,effect),
                5=>self.swap.as_mut().ok_or_else(||ValueError::invariant("worksheet swap absent"))?.set_applied(true,original,parent,self.post.as_mut().ok_or_else(||ValueError::invariant("worksheet private post absent"))?.as_mut(),effect),
                _=>return Err(ValueError::invariant("worksheet undo phase changed")),
            };
            let Some(mut progress)=outcome.result? else{return Ok(None);};if !effect.performed(1)?{return Err(ValueError::invariant("worksheet undo receipt placement exceeded Work"));}
            self.phase=match self.phase{0=>1,1=>if self.removal.as_ref().is_some_and(RetainedXmlCloneRemoval::removal_ready){2}else{1},2=>3,3=>4,4=>5,5=>6,_=>unreachable!()};self.pending=Some(Receipt{construction,work:action,binding});
            progress.copied_bytes=progress.copied_bytes.checked_add(2*size_of::<Option<Receipt>>()+size_of::<u8>()).ok_or_else(||ValueError::invariant("worksheet undo receipt extent overflow"))?;Ok(Some(progress))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📏 Quotes the source and accepted physical receipt checks for the retained splice frontier.
    pub fn removal_ready_demand()->RetirementDemand{RetirementDemand{depth:1,..Default::default()}}
    /// ⛽ Quotes original source, settled receipt and native removal readiness.
    pub fn removal_ready_work()->u64{3}
    /// 🧾 Borrows readiness only while the exact removal Post and original Work are accepted.
    pub fn removal_ready(&self,original:RetainedCloneRef<'_,XlsxSnapshot>,parent:RetainedCloneRef<'_,XmlNode>,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof,cx:&StepContext<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<bool>>{
        let before=effect.performed_work();let result=(||{
            if self.phase!=2{return Ok(Some(false));}
            if !retained_clone_grant_admits(effect.grant(),Self::removal_ready_demand())||effect.remaining_work_units()?<Self::removal_ready_work(){return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}self.check(original,parent,cx,effect,true)?;
            if !effect.performed(1)?{return Ok(None);}if self.receipt(loan,completion,work,proof)?!=OriginalConstructionAcceptStatus::Accepted{return Ok(Some(false));}
            if !effect.performed(1)?{return Err(ValueError::invariant("worksheet removal readiness exceeded Work"));}
            Ok(Some(self.removal.as_ref().is_some_and(RetainedXmlCloneRemoval::removal_ready)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 🧾 Borrows readiness of the owned removed node after its exact physical handback is accepted.
    pub fn removed_ready(&self,original:RetainedCloneRef<'_,XlsxSnapshot>,parent:RetainedCloneRef<'_,XmlNode>,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof,cx:&StepContext<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<bool>>{
        let before=effect.performed_work();let result=(||{
            if self.phase!=3{return Ok(Some(false));}
            if !retained_clone_grant_admits(effect.grant(),Self::removal_ready_demand())||effect.remaining_work_units()?<Self::removal_ready_work(){return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}self.check(original,parent,cx,effect,true)?;
            if !effect.performed(1)?{return Ok(None);}if self.receipt(loan,completion,work,proof)?!=OriginalConstructionAcceptStatus::Accepted{return Ok(Some(false));}
            if !effect.performed(1)?{return Err(ValueError::invariant("worksheet removed-node readiness exceeded Work"));}
            Ok(Some(self.removed.is_some()&&self.removal.as_ref().is_some_and(|removal|!removal.removal_active())))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ✅ Admits the private post only after the actual final swap Post and Work have settled.
    pub fn committed(&self,cx:&StepContext<'_>,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof)->Result<bool,ValueError>{if self.phase!=6{return Ok(false);}let read=self.read.as_ref().ok_or_else(||ValueError::invariant("worksheet undo read absent"))?;read.scratch_issuer(cx)?;if !read.current(){return Err(ValueError::invariant("worksheet undo Store revision changed"));}Ok(self.receipt(loan,completion,work,proof)?==OriginalConstructionAcceptStatus::Accepted)}
    /// 📏 Quotes rollback of one private removal, swap or cancellation seal.
    pub fn cancel_demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        let (mut demand,work)=match self.phase{
            0|3=>(RetirementDemand{copy_bytes:size_of::<u8>(),depth:1,..Default::default()},1),
            1|2 if !self.removal.as_ref().is_some_and(RetainedXmlCloneRemoval::removal_active)=>(RetirementDemand{copy_bytes:size_of::<u8>(),depth:1,..Default::default()},1),
            1|2=>{let step=RetainedXmlChildRemoval::step_demand();let end=RetainedXmlChildRemoval::finish_demand();(RetirementDemand{copy_bytes:step.copy_bytes.max(end.copy_bytes),depth:step.depth.max(end.depth),..Default::default()},2)},
            4 if self.swap.is_none()=>(RetirementDemand{copy_bytes:size_of::<u8>(),depth:1,..Default::default()},1),
            4|9=>(WorksheetChildrenSwap::handback_demand(),2),5 if self.swap.as_ref().is_some_and(WorksheetChildrenSwap::applied)=>(WorksheetChildrenSwap::swap_demand(),2),
            5=>(WorksheetChildrenSwap::handback_demand(),2),6=>(WorksheetChildrenSwap::swap_demand(),2),
            _=>return Ok((RetirementDemand::default(),0)),
        };demand.copy_bytes=demand.copy_bytes.checked_add(2*size_of::<Option<Receipt>>()+size_of::<u8>()).ok_or_else(||ValueError::invariant("worksheet undo cancellation extent overflow"))?;Ok((demand,work+2))
    }
    /// ♻️ Reverses the private swap or removal, accepting either settled Post outcome only for retirement.
    pub fn cancel(&mut self,original:RetainedCloneRef<'_,XlsxSnapshot>,parent:RetainedCloneRef<'_,XmlNode>,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof,cx:&StepContext<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{if self.phase==8{return Ok(None);}let (demand,work_needed)=self.cancel_demand()?;if work_needed==0{return Err(ValueError::invariant("worksheet undo cancellation phase invalid"));}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work_needed{return Ok(None);}
            let construction=effect.construction_action().ok_or_else(||ValueError::invariant("worksheet undo needs its original construction action"))?;let action=effect.work_identity().action_identity();let binding=OriginalWorkBindingIdentity::from_effect(effect);
            if !effect.performed(1)?{return Ok(None);}if !cx.original_retirement_active(){return Err(ValueError::invariant("worksheet undo cancellation needs original retirement"));}self.check(original,parent,cx,effect,false)?;if self.pending.is_some(){self.receipt(loan,completion,work,proof)?;}
            let rollback=self.phase==6||self.phase==5&&self.swap.as_ref().is_some_and(WorksheetChildrenSwap::applied);
            let outcome=match self.phase{
                0|3=>{if !effect.performed(1)?{return Ok(None);}RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<u8>(),..Default::default()})),work:1}},
                1|2 if !self.removal.as_ref().is_some_and(RetainedXmlCloneRemoval::removal_active)=>{if !effect.performed(1)?{return Ok(None);}RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<u8>(),..Default::default()})),work:1}},
                1|2=>self.removal.as_mut().ok_or_else(||ValueError::invariant("worksheet clone removal absent"))?.cancel_removal(parent,effect),
                4 if self.swap.is_none()=>{if !effect.performed(1)?{return Ok(None);}RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<u8>(),..Default::default()})),work:1}},
                5 if rollback=>self.swap.as_mut().ok_or_else(||ValueError::invariant("worksheet swap absent"))?.set_applied(false,original,parent,self.post.as_mut().ok_or_else(||ValueError::invariant("worksheet private post absent"))?.as_mut(),effect),
                4|5|9=>WorksheetChildrenSwap::handback(&mut self.swap,original,parent,self.post.as_mut().ok_or_else(||ValueError::invariant("worksheet private post absent"))?.as_mut(),self.slot.as_mut().ok_or_else(||ValueError::invariant("worksheet private slot absent"))?.as_mut(),effect),
                6=>self.swap.as_mut().ok_or_else(||ValueError::invariant("worksheet swap absent"))?.set_applied(false,original,parent,self.post.as_mut().ok_or_else(||ValueError::invariant("worksheet private post absent"))?.as_mut(),effect),
                _=>return Err(ValueError::invariant("worksheet undo cancellation phase invalid")),
            };
            let Some(mut progress)=outcome.result? else{return Ok(None);};if !effect.performed(1)?{return Err(ValueError::invariant("worksheet undo cancellation receipt exceeded Work"));}
            self.phase=match self.phase{1|2=>if self.removal.as_ref().is_some_and(RetainedXmlCloneRemoval::removal_active){self.phase}else{8},_ if rollback=>9,_=>8};self.pending=Some(Receipt{construction,work:action,binding});
            progress.copied_bytes=progress.copied_bytes.checked_add(2*size_of::<Option<Receipt>>()+size_of::<u8>()).ok_or_else(||ValueError::invariant("worksheet undo cancellation extent overflow"))?;Ok(Some(progress))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📏 Quotes returning all still-owned private and displaced values.
    pub fn handback_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<WorksheetSparseUndoParts>>(),depth:1,..Default::default()}}
    /// 📤 Returns all owners only after an accepted commit or a settled cancellation turn.
    pub fn handback(owner:&mut Option<Self>,original:RetainedCloneRef<'_,XlsxSnapshot>,parent:RetainedCloneRef<'_,XmlNode>,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof,output:&mut Option<WorksheetSparseUndoParts>,cx:&StepContext<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{let Some(current)=owner.as_ref() else{return Ok(None);};if output.is_some()||!matches!(current.phase,6|8){return Err(ValueError::invariant("worksheet undo handback unavailable"));}
            let demand=Self::handback_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}if !effect.performed(1)?{return Ok(None);}if current.phase==8&&!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet undo cancellation needs original retirement"));}current.check(original,parent,cx,effect,current.phase==6)?;
            let status=current.receipt(loan,completion,work,proof)?;if current.phase==6&&status!=OriginalConstructionAcceptStatus::Accepted{return Err(ValueError::invariant("worksheet undo commit Post refused"));}
            if !effect.performed(1)?{return Ok(None);}let mut current=owner.take().expect("checked worksheet undo");*output=Some(WorksheetSparseUndoParts{committed:current.phase==6,read:ManuallyDrop::new(current.read.take()),post:ManuallyDrop::new(current.post.take()),removal:ManuallyDrop::new(current.removal.take()),clone:ManuallyDrop::new(current.clone.take()),slot:ManuallyDrop::new(current.slot.take()),removed:ManuallyDrop::new(current.removed.take()),swap:ManuallyDrop::new(current.swap.take())});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
