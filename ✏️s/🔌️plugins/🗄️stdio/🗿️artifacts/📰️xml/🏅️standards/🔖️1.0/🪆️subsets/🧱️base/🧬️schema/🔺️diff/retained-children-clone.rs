//! 🧬 Original-source XML child-vector clone custody.
use super::XmlNode;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalConstructionCompletion,OriginalConstructionLoan,OriginalEffectAction,OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity,OriginalSourceTurnIssuerIdentity,OriginalWorkActionProof,OriginalWorkBorrow,RetainedCloneClose,RetainedCloneCursor,RetainedCloneRef,RetainedCloneSelection,RetainedFieldCursor,RetainedOwnedProjectionAdmission,retained_clone_grant_admits}};
use std::mem::{ManuallyDrop,size_of};

/// ♻️ Selects the first live child of an original XML clone during retirement.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RetainedXmlChildrenClose { Begin, Cursor, Source, Output, Owner }

/// 📦 Owns the genuine child-vector alias, native clone cursor and private cloned output.
pub struct RetainedXmlChildrenClone{issuer:OriginalSourceTurnIssuerIdentity,parent:(u64,usize,usize,usize),source:RetainedOwnedProjectionAdmission<Vec<XmlNode>>,cursor:RetainedFieldCursor<Vec<XmlNode>>,output:ManuallyDrop<Option<Vec<XmlNode>>>}
impl Drop for RetainedXmlChildrenClone{fn drop(&mut self){assert!(std::thread::panicking()||self.output.is_none(),"XML children clone output requires paid handback or retirement");if self.output.is_none(){unsafe{ManuallyDrop::drop(&mut self.output);}}}}
impl RetainedXmlChildrenClone{
    /// 📏 Quotes movement of the original alias and placement of the native clone cursor.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<RetainedOwnedProjectionAdmission<Vec<XmlNode>>>>(),depth:1,..Default::default()}}
    /// ⛽ Quotes native field initialization plus original parent/source validation and placement.
    pub fn birth_work()->Result<u64,ValueError>{RetainedFieldCursor::<Vec<XmlNode>>::embedded_birth_work()?.checked_add(2).ok_or_else(||ValueError::invariant("XML children clone birth work overflow"))}
    /// 🎟️ Takes only an alias projected from this exact original element.
    pub fn receive(parent:RetainedCloneRef<'_,XmlNode>,source:&mut Option<RetainedOwnedProjectionAdmission<Vec<XmlNode>>>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_some()||source.is_none(){return Err(ValueError::invariant("XML children clone input unavailable"));}
            let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML children clone requires original Source"))?.issuer();let demand=Self::birth_demand();let work=Self::birth_work()?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}let XmlNode::Element{children,..}=parent.get() else{return Err(ValueError::invariant("XML children clone parent is not an element"));};
            let alias=source.as_ref().expect("checked XML children alias").borrow()?;let identity=parent.reference_identity();
            if alias.reference_identity()!=(identity.0,identity.2,std::ptr::from_ref(children) as usize,0){return Err(ValueError::invariant("XML children clone alias is not its original field"));}
            if !effect.performed(work-1)?{return Ok(None);}*output=Some(Self{issuer,parent:identity,source:source.take().expect("checked XML children alias"),cursor:Default::default(),output:ManuallyDrop::new(None)});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    fn issuer(&self,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{let turn=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML children clone requires original Source"))?;if turn.issuer()!=self.issuer{return Err(ValueError::invariant("XML children clone source changed"));}Ok(())}
    /// 🪪 Checks the same original parent and Work issuer without issuing an alias.
    pub fn matches_original(&self,parent:RetainedCloneRef<'_,XmlNode>,effect:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{self.issuer(effect)?;Ok(parent.reference_identity()==self.parent)}
    /// ✅ Reports a private vector whose native clone and original alias have closed.
    pub fn handback_ready(&self)->bool{self.cursor.terminal_is_empty()&&self.source.terminal_is_empty()&&self.output.is_some()}
    /// 📏 Quotes the actual retained vector clone frontier.
    pub fn selection(&self,body:usize,maximum:u64)->Result<RetainedCloneSelection,ValueError>{self.cursor.advance_selection(self.source.borrow()?,body,maximum)}
    /// ⏭️ Forwards the original clone action or its already selected recovery.
    pub fn advance_into<'r>(&mut self,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
        self.issuer(effect)?;let source=self.source.borrow()?;if recover{self.cursor.recover_advance_into(source,body,maximum,effect,reply)}else{self.cursor.advance_into(source,body,maximum,effect,reply)}
    }
    /// ✅ Reports a fully cloned vector still held by the native cursor.
    pub fn clone_ready(&self)->bool{self.cursor.output_ready()}
    /// 📏 Quotes moving the native clone into this owner's private stable slot.
    pub fn capture_demand(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((self.cursor.take_demand()?,self.cursor.take_work_demand()?))}
    /// 📥 Captures or recovers the exact native clone output into the private slot.
    pub fn capture_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
        self.issuer(effect)?;if recover{self.cursor.recover_take(&mut self.output,effect,reply)}else{self.cursor.take(&mut self.output,effect,reply)}
    }
    /// 📏 Quotes the native clone close transition.
    pub fn begin_close_demand(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((self.cursor.begin_close_demand()?,self.cursor.begin_close_work_demand()?))}
    /// 🛑 Starts or recovers the actual native clone close.
    pub fn begin_close_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.issuer(effect)?;if recover{self.cursor.recover_begin_close_into(effect,reply)}else{self.cursor.begin_close_into(effect,reply)}}
    /// 📏 Quotes source-bound recursive clone retirement.
    pub fn close_demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{let source=self.source.borrow()?;Ok((self.cursor.close_bound_demands(source,body)?,self.cursor.close_bound_work_demand(source,body)?))}
    /// ♻️ Returns the actual clone child under its original alias.
    pub fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.issuer(effect)?;let source=self.source.borrow()?;if recover{self.cursor.recover_close_bound_into(source,body,effect,reply)}else{self.cursor.close_bound_into(source,body,effect,reply)}}
    /// 👶 Reports whether the native clone requires its original retirement birth.
    pub fn requires_original_birth(&self)->bool{self.cursor.requires_original_birth()}
    /// 🎟️ Drives native clone retirement birth through its original loan.
    pub fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{self.cursor.close_original_birth_step(original,grant)}
    /// 🪪 Reports whether native retirement requires the original controller.
    pub fn requires_original_control(&self)->bool{self.cursor.requires_original_control()}
    /// 📏 Quotes the native clone's original-controller close turn.
    pub fn close_original_demand(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{Ok((self.cursor.close_demands(body)?,self.cursor.close_work_demand(body)?))}
    /// 🧵 Lends or recovers the original-controller close reply.
    pub fn close_original_into<'r>(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.issuer(effect)?;if recover{self.cursor.recover_close_original_into(original,body,effect,reply)}else{self.cursor.close_original_into(original,body,effect,reply)}}
    /// 🧭 Selects the close step by the remaining native owner.
    pub fn close_stage(&self)->RetainedXmlChildrenClose{
        use RetainedXmlChildrenClose::*;
        if !self.cursor.terminal_is_empty(){
            if self.cursor.close_started(){Cursor}else{Begin}
        }else if !self.source.terminal_is_empty(){Source}
        else if self.output.is_some(){Output}
        else{Owner}
    }

    /// 📏 Lends the original source alias for a stationary closure quote.
    pub fn source_retirement_ref(&self)->Option<&RetainedOwnedProjectionAdmission<Vec<XmlNode>>>{
        self.cursor.terminal_is_empty().then_some(&self.source)
    }

    /// 🪢 Lends the actual source admission only after its clone child has closed.
    pub fn source_retirement(&mut self)->Option<&mut RetainedOwnedProjectionAdmission<Vec<XmlNode>>>{self.cursor.terminal_is_empty().then_some(&mut self.source)}
    /// 📏 Quotes return of the already captured vector after both native owners close.
    pub fn output_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<Vec<XmlNode>>>(),depth:1,..Default::default()}}
    /// 📤 Hands back the private clone after the caller has settled its original capture reply.
    pub fn take_output(&mut self,output:&mut Option<Vec<XmlNode>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            self.issuer(effect)?;if !self.cursor.terminal_is_empty()||!self.source.terminal_is_empty()||output.is_some(){return Err(ValueError::invariant("XML children clone is not ready for handback"));}
            if self.output.is_none(){return Ok(None);}let demand=Self::output_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}*output=self.output.take();Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻️ Starts controlled retirement of an unpublished clone after its native source closes.
    pub fn retire_output(&mut self,retirement:&mut RetainedCloneClose,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneStep>>{
        if let Err(error)=self.issuer(effect){return RetainedWorkOutcome{result:Err(error),work:0};}
        if !self.cursor.terminal_is_empty()||!self.source.terminal_is_empty(){return RetainedWorkOutcome{result:Err(ValueError::invariant("XML children clone source still active")),work:0};}
        retirement.begin_granted(&mut self.output,effect)
    }
    /// ✅ Reports that native children, alias and private output have all left this owner.
    pub fn terminal_is_empty(&self)->bool{self.cursor.terminal_is_empty()&&self.source.terminal_is_empty()&&self.output.is_none()}
    /// 📏 Quotes release of the terminal fixed owner.
    pub fn release_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// ♻️ Returns only a fully empty owner on its original Source.
    pub fn release(owner:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{let Some(current)=owner.as_ref() else{return Ok(None);};current.issuer(effect)?;if !current.terminal_is_empty(){return Err(ValueError::invariant("XML children clone retirement incomplete"));}
            let demand=Self::release_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(None);}if !effect.performed(1)?{return Ok(None);}*owner=None;
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}

/// 🧷 Lends the original parent and its current dispatch to the native capture producer.
pub struct RetainedXmlCaptureContext<'a>{pub parent:RetainedCloneRef<'a,XmlNode>,pub turn:OriginalSourceTurnIdentity}

/// 📨 Keeps the actual clone owner resident in the framework's original-effect authority.
pub struct RetainedXmlCaptureProducer{clone:ManuallyDrop<Option<RetainedXmlChildrenClone>>}
impl Drop for RetainedXmlCaptureProducer{fn drop(&mut self){assert!(std::thread::panicking()||self.clone.is_none(),"XML clone capture requires paid owner handback");if self.clone.is_none(){unsafe{ManuallyDrop::drop(&mut self.clone);}}}}
impl RetainedXmlCaptureProducer{
    /// 🌱 Wraps an already admitted clone; the caller funds its containing authority placement.
    pub fn new(clone:RetainedXmlChildrenClone)->Self{Self{clone:ManuallyDrop::new(Some(clone))}}
    /// 📏 Quotes the resident native clone's actual capture frontier.
    pub fn capture_demand(&self)->Result<(RetirementDemand,u64),ValueError>{self.clone.as_ref().ok_or_else(||ValueError::invariant("XML clone capture owner absent"))?.capture_demand()}
    /// 📏 Quotes the framework's accepted-capture action clearance.
    pub fn finish_accepted_demand()->Result<RetirementDemand,ValueError>{OriginalEffectAuthority::<Self>::finish_success_demand::<ValueError>()}
    /// 🧾 Clears the native capture action only with its actual accepted Copy Post and finished Work.
    pub fn finish_accepted_into<'r>(authority:&mut OriginalEffectAuthority<Self>,context:&RetainedXmlCaptureContext<'_>,action:&mut Option<OriginalEffectAction<RetainedCloneStep,ValueError>>,copied:&Option<RetainedCloneStep>,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
        if !matches!(copied,Some(RetainedCloneStep::Complete(_))){return Err(ValueError::invariant("XML clone capture success is not complete"));}
        let demand=Self::finish_accepted_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
        if !effect.performed(1)?{return Err(ValueError::invariant("XML clone capture proof exceeded Work"));}
        let action_ref=action.as_ref().ok_or_else(||ValueError::invariant("XML clone capture action absent"))?;
        let accepted=authority.success_proof(context,action_ref,loan,completion,work,proof)?;
        authority.finish_success_into(context,action,&accepted,effect,reply)
    }
    /// 📏 Quotes movement of the idle producer's retained clone.
    pub fn handback_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<RetainedXmlChildrenClone>>(),depth:1,..Default::default()}}
    /// 📤 Returns the clone after its authority has finished and transferred the producer.
    pub fn handback(producer:&mut Option<Self>,parent:RetainedCloneRef<'_,XmlNode>,output:&mut Option<RetainedXmlChildrenClone>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{let Some(current)=producer.as_ref() else{return Ok(None);};if output.is_some(){return Err(ValueError::invariant("XML clone capture handback slot occupied"));}
            let demand=Self::handback_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}let clone=current.clone.as_ref().ok_or_else(||ValueError::invariant("XML clone capture owner absent"))?;if !clone.matches_original(parent,effect)?{return Err(ValueError::invariant("XML clone capture original changed"));}
            if !effect.performed(1)?{return Ok(None);}let mut current=producer.take().expect("checked XML clone capture");*output=current.clone.take();Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
impl OriginalEffectProducer for RetainedXmlCaptureProducer{
    type Output=RetainedCloneStep;
    type Failure=ValueError;
    type Context<'turn,'source>=RetainedXmlCaptureContext<'turn> where 'source:'turn;
    fn validate_context<'turn,'source>(&self,context:&Self::Context<'turn,'source>)->Result<(),ValueError> where 'source:'turn{
        let clone=self.clone.as_ref().ok_or_else(||ValueError::invariant("XML clone capture owner absent"))?;
        if clone.parent!=context.parent.reference_identity()||clone.issuer!=context.turn.issuer(){return Err(ValueError::invariant("XML clone capture original changed"));}Ok(())
    }
    fn source_turn<'turn,'source>(&self,context:&Self::Context<'turn,'source>)->Option<OriginalSourceTurnIdentity> where 'source:'turn{Some(context.turn)}
    fn receive<'reply,'turn,'source>(&mut self,_:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'reply,Self::Output,Self::Failure>,ValueError> where 'source:'turn{
        self.clone.as_mut().ok_or_else(||ValueError::invariant("XML clone capture owner absent"))?.capture_into(effect,reply,false)
    }
    fn recover<'reply,'turn,'source>(&mut self,_:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'reply,Self::Output,Self::Failure>,ValueError> where 'source:'turn{
        self.clone.as_mut().ok_or_else(||ValueError::invariant("XML clone capture owner absent"))?.capture_into(effect,reply,true)
    }
}
