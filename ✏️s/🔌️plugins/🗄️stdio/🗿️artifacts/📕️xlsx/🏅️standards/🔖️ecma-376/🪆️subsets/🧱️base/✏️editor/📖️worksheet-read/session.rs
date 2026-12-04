//! 🧵 Resident original-source worksheet revision owners.
use super::{OriginalWorksheetRead,control::{self,ControlBirth,ControlClose},future_birth::{WorksheetFutureBirth,WorksheetFutureCandidate},revision::{WorksheetRevisionAuthority,WorksheetRevisionDriver,WorksheetRevisionFuture,WorksheetRevisionOutput,WorksheetRevisionOwners,WorksheetRevisionStep}};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot,vocabulary::revision::RevisionPollTurn};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::WorksheetAddressCursor;
use std::{mem::size_of,sync::{Arc,Mutex}};

type Control=Arc<Mutex<RevisionPollTurn>>;
type Cursor=Option<Box<WorksheetAddressCursor>>;
type Source=Option<OriginalWorksheetRead>;

/// 📦 Holds the actual paid children and result slots across original-source turns.
pub struct WorksheetRevisionSession{
    settled:bool,binding:Option<OriginalSourceBinding>,closing:bool,authority:Option<WorksheetRevisionAuthority>,pending:Option<bool>,birth:Option<ControlBirth>,
    control:Option<Control>,future_control:Option<Control>,future:WorksheetFutureBirth,
    candidate:Option<WorksheetFutureCandidate>,driver:Option<WorksheetRevisionDriver>,
    returned:Option<WorksheetRevisionOutput>,owners:Option<WorksheetRevisionOwners>,close:Option<ControlClose>,
}
/// 🚦 The real next child operation; retirement phases require the original retirement turn.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetRevisionSessionPhase{Bind,Authority,Pending,ControlBirth,ControlBuild,ControlOutput,Alias,FutureAllocate,FuturePublish,Candidate,DriverBirth,DriverClose,Poll,DriverParts,FutureClose,ControlReturn,Handback,ControlCloseBirth,ControlClose,PartialControlClose,VacantClose,Complete}
impl WorksheetRevisionSessionPhase{
    /// ♻️ Reports whether the next operation requires the original retirement source.
    pub fn retirement(self)->bool{matches!(self,Self::DriverClose|Self::DriverParts|Self::FutureClose|Self::ControlReturn|Self::Handback|Self::ControlCloseBirth|Self::ControlClose|Self::PartialControlClose|Self::VacantClose)}
}
impl WorksheetRevisionSession{
    fn empty()->Self{Self{settled:false,binding:None,closing:false,authority:None,pending:None,birth:None,control:None,future_control:None,future:WorksheetFutureBirth::default(),candidate:None,driver:None,returned:None,owners:None,close:None}}
    /// 📏 Quotes creation of the resident inline session owner.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 🎟️ Creates session storage under the original source without moving the read.
    pub fn receive(source:&OriginalWorksheetRead,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("revision session slot occupied").into());}
        if !source.matches_turn(cx)||!source.current(){return Err(ValueError::invariant("revision session birth source changed").into());}
        let demand=Self::birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false);}
        let grant=cx.retained_grant();let binding=OriginalSourceBinding::borrow(cx);
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            let mut session=Self::empty();session.binding=Some(binding);*output=Some(session);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        if let Some(session)=output.as_mut(){session.settled=true;}Ok(output.is_some())
    }
    /// 🧾 Reports an unrecoverable rejected session-birth ledger receipt.
    pub fn birth_ledger_fault(&self)->bool{!self.settled}
    /// 📏 Quotes paid retirement of the empty resident session metadata.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// ♻️ Returns the completed inline session slot on its original retirement source.
    pub fn retire(output:&mut Option<Self>,cursor:&Cursor,source:&Source,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(session)=output.as_ref() else{return Ok(true);};
        if !session.settled||!cx.original_retirement_active()||!session.binding.is_some_and(|binding|binding.matches(cx)){return Err(ValueError::invariant("revision session retirement source changed").into());}
        if session.phase(cursor,source)!=WorksheetRevisionSessionPhase::Complete{return Err(ValueError::invariant("revision session retirement incomplete").into());}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            drop(output.take());Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_none())
    }
    /// 🔎 Infers the next operation from the actual resident owners.
    pub fn phase(&self,cursor:&Cursor,source:&Source)->WorksheetRevisionSessionPhase{
        use WorksheetRevisionSessionPhase as P;
        if self.binding.is_none(){return P::Bind;}
        if let Some(close)=self.close.as_ref(){return if close.is_empty(){P::Complete}else{P::ControlClose};}
        if let Some(driver)=self.driver.as_ref(){
            if self.returned.is_some(){
                let Some(owners)=self.owners.as_ref() else{return P::DriverParts;};
                if !owners.future_is_empty(){return P::FutureClose;}
                if !owners.is_empty(){return P::ControlReturn;}
                return P::Handback;
            }
            if self.owners.is_some(){return P::ControlCloseBirth;}
            if self.closing&&!driver.is_closing(){return P::DriverClose;}
            return P::Poll;
        }
        if self.candidate.is_some(){return P::DriverBirth;}
        if self.future.is_published(){return P::Candidate;}
        if self.closing{
            if self.future.is_vacant(){return P::VacantClose;}
            if let Some(birth)=self.birth.as_ref(){
                if birth.recovery_demand().copy_bytes!=0{return P::PartialControlClose;}
                if self.control.is_some(){return P::ControlCloseBirth;}
                if birth.is_published(){return P::ControlOutput;}
                if !birth.is_empty(){return P::PartialControlClose;}
            }
            return P::Complete;
        }
        if self.authority.is_none(){return P::Authority;}
        match self.pending{None=>return P::Pending,Some(false)=>return P::Complete,Some(true)=>{}}
        let Some(birth)=self.birth.as_ref() else{return P::ControlBirth;};
        if self.control.is_none(){return if birth.is_published(){P::ControlOutput}else{P::ControlBuild};}
        if self.future_control.is_none(){return P::Alias;}
        if !self.future.is_vacant(){return P::FutureAllocate;}
        if cursor.is_some()&&source.is_some(){return P::FuturePublish;}
        P::Complete
    }
    /// 📏 Quotes the next real operation and whether it needs original retirement.
    pub fn demand(&self,cursor:&Cursor,source:&Source)->Result<(RetirementDemand,bool),ValueError>{
        use WorksheetRevisionSessionPhase as P;
        let phase=self.phase(cursor,source);
        let demand=match phase{
            P::Bind=>RetirementDemand{copy_bytes:size_of::<Option<OriginalSourceBinding>>(),depth:1,..Default::default()},
            P::Authority=>Self::authority_demand(),P::Pending=>Self::pending_demand(),P::ControlBirth=>Self::control_birth_demand(),
            P::ControlBuild=>self.control_demand()?.0,P::ControlOutput=>Self::control_output_demand(),P::Alias=>Self::alias_demand(),
            P::FutureAllocate=>self.future_allocation_demand(cursor,source)?,P::FuturePublish=>self.publication_demand()?,
            P::Candidate=>Self::candidate_demand(),P::DriverBirth=>Self::driver_birth_demand(),
            P::DriverClose=>RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()},P::Poll=>self.driver_demand()?,
            P::DriverParts=>Self::driver_parts_demand(),P::FutureClose=>self.future_close_demand()?,P::ControlReturn=>Self::driver_control_demand(),
            P::Handback=>Self::handback_demand(),P::ControlCloseBirth=>Self::control_close_birth_demand(),P::ControlClose=>self.control_alias_close_demand()?,
            P::PartialControlClose=>self.control_close_demand()?,P::VacantClose=>self.future_cancel_demand()?,P::Complete=>RetirementDemand::default(),
        };
        Ok((demand,phase.retirement()||self.closing&&matches!(phase,P::ControlOutput|P::Candidate|P::DriverBirth|P::Poll)))
    }
    /// 📏 Quotes the persistent cancellation stamp.
    pub fn cancel_demand(&self)->RetirementDemand{if self.closing{RetirementDemand::default()}else{RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()}}}
    /// 🛑 Pays the persistent cancellation stamp on the exact initiating source.
    pub fn cancel(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled||!cx.original_retirement_active()||!self.binding.is_some_and(|binding|binding.matches(cx)){return Err(ValueError::invariant("revision cancellation source changed").into());}
        if self.closing{return Ok(true);}
        let demand=self.cancel_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            self.closing=true;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(self.closing)
    }
    /// ⏭️ Runs one source-bound operation; caller enters retirement when quoted.
    pub fn advance(&mut self,cursor:&mut Cursor,source:&mut Source,result:&mut Option<Result<(),&'static str>>,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        use WorksheetRevisionSessionPhase as P;
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled{return Err(ValueError::invariant("revision session birth receipt rejected").into());}
        let phase=self.phase(cursor,source);
        if phase==P::Bind{
            let read=source.as_ref().ok_or_else(||ValueError::invariant("revision source absent"))?;
            if !read.matches_turn(cx)||!read.matches(generation,revision,owner){return Err(ValueError::invariant("revision session source changed").into());}
            let demand=self.demand(cursor,source)?.0;
            if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false);}
            let grant=cx.retained_grant();let binding=OriginalSourceBinding::borrow(cx);
            let Some((step,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
                self.binding=Some(binding);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })? else{return Ok(false);};
            receive_original_retained_work(cx,RetainedWorkOutcome{result:step,work})?;return Ok(false);
        }
        if !self.binding.is_some_and(|binding|binding.matches(cx)){return Err(ValueError::invariant("revision session source changed").into());}
        match phase{
            P::Authority=>{self.receive_authority(source.as_ref().ok_or_else(||ValueError::invariant("revision source absent"))?,generation,revision,owner,cx)?;},
            P::Pending=>{self.check_pending(cursor.as_ref().ok_or_else(||ValueError::invariant("revision cursor absent"))?,generation,revision,owner,cx)?;},
            P::ControlBirth=>{self.receive_control(source.as_ref().ok_or_else(||ValueError::invariant("revision source absent"))?,cx)?;},
            P::ControlBuild=>{self.build_control(source.as_ref().ok_or_else(||ValueError::invariant("revision source absent"))?,cx)?;},
            P::ControlOutput=>{let source=source.as_ref().ok_or_else(||ValueError::invariant("revision source absent"))?;if self.closing{self.take_control_output_for_close(source,cx)?;}else{self.take_control_output(source,cx)?;}},
            P::Alias=>{self.make_alias(source.as_ref().ok_or_else(||ValueError::invariant("revision source absent"))?,cx)?;},
            P::FutureAllocate=>{self.allocate_future(cursor,source,generation,revision,owner,cx)?;},
            P::FuturePublish=>{self.publish_future(cursor,source,generation,revision,owner,cx)?;},
            P::Candidate=>{self.take_candidate(self.closing,cx)?;},P::DriverBirth=>{self.receive_driver(self.closing,cx)?;},
            P::DriverClose=>{self.begin_driver_close(cx)?;},
            P::Poll=>{if self.poll(generation,revision,owner,cx)?==WorksheetRevisionStep::CloseRequired{return Err(ValueError::invariant("revision requires cancellation").into());}},
            P::DriverParts=>{self.take_driver_parts(cx)?;},P::FutureClose=>{self.close_future(cx)?;},P::ControlReturn=>{self.take_driver_control(cx)?;},
            P::Handback=>{self.handback(cursor,source,result,cx)?;},
            P::ControlCloseBirth=>{self.receive_control_close(source.as_ref().ok_or_else(||ValueError::invariant("revision source absent"))?,cx)?;},
            P::ControlClose=>{self.close_control_alias(cx)?;},P::PartialControlClose=>{self.close_control_birth(cx)?;},P::VacantClose=>{self.cancel_future(cx)?;},
            P::Complete=>return Ok(true),P::Bind=>unreachable!(),
        }
        Ok(false)
    }
    /// 📏 Quotes cancellation or the next original-source retirement operation.
    pub fn close_demand(&self,cursor:&Cursor,source:&Source)->Result<RetirementDemand,ValueError>{
        if !self.closing{return Ok(self.cancel_demand());}
        Ok(self.demand(cursor,source)?.0)
    }
    /// ♻️ Closes the resident session without borrowing a snapshot owner or operation metadata.
    pub fn close_step(&mut self,cursor:&mut Cursor,source:&mut Source,result:&mut Option<Result<(),&'static str>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        use WorksheetRevisionSessionPhase as P;
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled||!cx.original_retirement_active()||!self.binding.is_some_and(|binding|binding.matches(cx)){return Err(ValueError::invariant("revision session close source changed").into());}
        if !self.closing{self.cancel(cx)?;return Ok(false);}
        match self.phase(cursor,source){
            P::ControlOutput=>{self.take_control_output_for_close(source.as_ref().ok_or_else(||ValueError::invariant("revision source absent"))?,cx)?;},
            P::VacantClose=>{self.cancel_future(cx)?;},P::PartialControlClose=>{self.close_control_birth(cx)?;},
            P::Candidate=>{self.take_candidate(true,cx)?;},P::DriverBirth=>{self.receive_driver(true,cx)?;},
            P::DriverClose=>{self.begin_driver_close(cx)?;},
            P::Poll=>{self.driver.as_mut().ok_or_else(||ValueError::invariant("revision driver absent"))?.close_step(&mut self.returned,cx)?;},
            P::DriverParts=>{self.take_driver_parts(cx)?;},P::FutureClose=>{self.close_future(cx)?;},P::ControlReturn=>{self.take_driver_control(cx)?;},
            P::Handback=>{self.handback(cursor,source,result,cx)?;},
            P::ControlCloseBirth=>{self.receive_control_close(source.as_ref().ok_or_else(||ValueError::invariant("revision source absent"))?,cx)?;},
            P::ControlClose=>{self.close_control_alias(cx)?;},P::Complete=>return Ok(true),
            _=>return Err(ValueError::invariant("revision session cannot close this owner state").into()),
        }
        Ok(false)
    }
    /// 📏 Quotes authority capture for the pending worksheet revision.
    pub fn authority_demand()->RetirementDemand{WorksheetRevisionAuthority::demand()}
    /// 🔐 Captures the same original Store and physical-source authority.
    pub fn receive_authority(&mut self,source:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        WorksheetRevisionAuthority::receive(source,generation,revision,owner,&mut self.authority,cx)
    }
    /// 📏 Quotes the single pending-revision observation.
    pub fn pending_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<bool>>(),depth:1,..Default::default()}}
    /// 🔎 Pays the real cursor revision scheduling check.
    pub fn check_pending(&mut self,cursor:&WorksheetAddressCursor,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.authority.as_ref().ok_or_else(||ValueError::invariant("revision authority absent"))?.pending(cursor,generation,revision,owner,&mut self.pending,cx)
    }
    /// 📍 Borrows the paid scheduling result without transferring it.
    pub fn pending(&self)->Option<bool>{self.pending}
    /// 📏 Quotes construction of the resident control owner.
    pub fn control_birth_demand()->RetirementDemand{ControlBirth::birth_demand()}
    /// 🏗️ Starts the real source-bound control only for a pending revision.
    pub fn receive_control(&mut self,source:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.pending!=Some(true){return Err(ValueError::invariant("worksheet revision not pending").into());}
        ControlBirth::receive(source,&mut self.birth,cx)
    }
    /// 📏 Quotes the next real shared-control construction operation.
    pub fn control_demand(&self)->Result<(RetirementDemand,u64),ValueError>{self.birth.as_ref().ok_or_else(||ValueError::invariant("control birth absent"))?.demand()}
    /// ⏭️ Advances the framework control construction.
    pub fn build_control(&mut self,source:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.birth.as_mut().ok_or_else(||ValueError::invariant("control birth absent"))?.step(source,cx)
    }
    /// 📏 Quotes the existing control publication handoff.
    pub fn control_output_demand()->RetirementDemand{ControlBirth::output_demand()}
    /// 📤 Transfers the published control into its resident slot.
    pub fn take_control_output(&mut self,source:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.birth.as_mut().ok_or_else(||ValueError::invariant("control birth absent"))?.take_output(source,cx,&mut self.control)
    }
    /// ♻️ Returns a published control for close even if its Store epoch is stale.
    pub fn take_control_output_for_close(&mut self,source:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.birth.as_mut().ok_or_else(||ValueError::invariant("control birth absent"))?.take_output_for_close(source,cx,&mut self.control)
    }
    /// 📏 Quotes the single real control alias used by the future.
    pub fn alias_demand()->RetirementDemand{control::clone_control_demand()}
    /// 🪢 Clones only the source-bound control on its funded original turn.
    pub fn make_alias(&mut self,source:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        control::clone_control(self.birth.as_ref().ok_or_else(||ValueError::invariant("control birth absent"))?,source,self.control.as_ref().ok_or_else(||ValueError::invariant("control absent"))?,&mut self.future_control,cx)
    }
    /// 📏 Quotes the actual future allocation while original owners remain in their slots.
    pub fn future_allocation_demand(&self,cursor:&Cursor,source:&Source)->Result<RetirementDemand,ValueError>{WorksheetFutureBirth::allocation_demand(cursor,source,&self.future_control)}
    /// 🎟️ Allocates stable future storage without moving the original owners.
    pub fn allocate_future(&mut self,cursor:&mut Cursor,source:&mut Source,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.future.allocate(cursor,source,&mut self.future_control,generation,revision,owner,cx)
    }
    /// 📏 Quotes publication of the exact source, cursor and control into the future.
    pub fn publication_demand(&self)->Result<RetirementDemand,ValueError>{self.future.publication_demand()}
    /// 📌 Publishes the original owners only after their future storage was funded.
    pub fn publish_future(&mut self,cursor:&mut Cursor,source:&mut Source,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.future.publish(cursor,source,&mut self.future_control,generation,revision,owner,cx)
    }
    /// 📏 Quotes the candidate handoff on either work or retirement.
    pub fn candidate_demand()->RetirementDemand{WorksheetFutureBirth::output_demand()}
    /// 📦 Retains the paid published candidate in the session.
    pub fn take_candidate(&mut self,closing:bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if closing{self.future.take_output_for_close(&mut self.candidate,cx)}else{self.future.take_output(&mut self.candidate,cx)}
    }
    /// 📏 Quotes transfer of the candidate and authority into the real driver.
    pub fn driver_birth_demand()->RetirementDemand{WorksheetRevisionDriver::receive_demand()}
    /// 🚗 Retains the actual one-item driver across turns.
    pub fn receive_driver(&mut self,closing:bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if closing{WorksheetRevisionDriver::receive_for_close(&mut self.candidate,&mut self.control,&mut self.authority,&mut self.driver,cx)}else{WorksheetRevisionDriver::receive(&mut self.candidate,&mut self.control,&mut self.authority,&mut self.driver,cx)}
    }
    /// 📏 Quotes the real next poll or returned-output publication.
    pub fn driver_demand(&self)->Result<RetirementDemand,ValueError>{self.driver.as_ref().ok_or_else(||ValueError::invariant("revision driver absent"))?.demand()}
    /// 🛑 Begins the driver's original-source cancellation protocol.
    pub fn begin_driver_close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.driver.as_mut().ok_or_else(||ValueError::invariant("revision driver absent"))?.begin_close(cx)}
    /// ⏭️ Runs one actual driver operation without moving the result out of the session.
    pub fn poll(&mut self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        self.driver.as_mut().ok_or_else(||ValueError::invariant("revision driver absent"))?.step(generation,revision,owner,&mut self.returned,cx)
    }
    /// 👁️ Borrows the completed result before the original owners are handed back.
    pub fn returned(&self)->Option<&WorksheetRevisionOutput>{self.returned.as_ref()}
    /// 📏 Quotes transfer of completed future and control ownership.
    pub fn driver_parts_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<WorksheetRevisionFuture>()+size_of::<Control>()+size_of::<Option<WorksheetRevisionOwners>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 📦 Receives the paid future and control owners after the result is returned.
    pub fn take_driver_parts(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.driver.as_mut().ok_or_else(||ValueError::invariant("revision driver absent"))?.take_parts(&self.returned,&mut self.owners,cx)
    }
    /// 📏 Quotes retirement of the exact completed pinned future.
    pub fn future_close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(self.owners.as_ref().ok_or_else(||ValueError::invariant("revision owners absent"))?.future_close_demand())}
    /// ♻️ Releases the completed pinned future on its original retirement source.
    pub fn close_future(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.owners.as_mut().ok_or_else(||ValueError::invariant("revision owners absent"))?.close_future(cx)}
    /// 📏 Quotes return of the completed driver's control alias.
    pub fn driver_control_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<Control>>()+2*size_of::<Option<RetainedCloneProgress>>(),depth:1,..Default::default()}}
    /// 📤 Returns the driver's control alias into its resident slot.
    pub fn take_driver_control(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.owners.as_mut().ok_or_else(||ValueError::invariant("revision owners absent"))?.take_control(&mut self.control,cx)}
    /// 📏 Quotes the exact result split and original owner handback.
    pub fn handback_demand()->RetirementDemand{
        RetirementDemand{copy_bytes:size_of::<Option<WorksheetRevisionOutput>>()+size_of::<Cursor>()+size_of::<Source>()+size_of::<Option<Control>>()+size_of::<Option<Result<(),&'static str>>>(),depth:1,..Default::default()}
    }
    /// 📤 Returns the exact original cursor and Store read under paid retirement.
    pub fn handback(&mut self,cursor:&mut Cursor,source:&mut Source,result:&mut Option<Result<(),&'static str>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active(){return Err(ValueError::invariant("revision handback needs original retirement").into());}
        if cursor.is_some()||source.is_some()||result.is_some()||self.future_control.is_some(){return Err(ValueError::invariant("revision handback destination occupied").into());}
        if !self.owners.as_ref().is_some_and(WorksheetRevisionOwners::is_empty){return Err(ValueError::invariant("revision owners not retired").into());}
        let Some((_,original,_,_))=self.returned.as_ref() else{return Ok(false);};
        if !original.matches_turn(cx)||!original.has_read(){return Err(ValueError::invariant("revision handback source changed").into());}
        let demand=Self::handback_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((step,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            let (returned_cursor,returned_source,returned_control,outcome)=self.returned.take().expect("checked revision result");
            *cursor=Some(returned_cursor);*source=Some(returned_source);self.future_control=Some(returned_control);*result=Some(outcome);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result:step,work})?;Ok(cursor.is_some())
    }
    /// 📏 Quotes capture of the one or two original control aliases.
    pub fn control_close_birth_demand()->RetirementDemand{ControlClose::receive_demand()}
    /// 🧹 Captures both exact returned control aliases for paid retirement.
    pub fn receive_control_close(&mut self,source:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        ControlClose::receive(self.birth.as_mut().ok_or_else(||ValueError::invariant("control birth absent"))?,source,&mut self.control,&mut self.future_control,&mut self.close,cx)
    }
    /// 📏 Quotes the next shared-control retirement operation.
    pub fn control_alias_close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(self.close.as_ref().ok_or_else(||ValueError::invariant("control close absent"))?.demand())}
    /// ♻️ Retires one returned control alias or its shared allocation.
    pub fn close_control_alias(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.close.as_mut().ok_or_else(||ValueError::invariant("control close absent"))?.step(cx)}
    /// 📏 Quotes partial control construction cancellation.
    pub fn control_close_demand(&self)->Result<RetirementDemand,ValueError>{self.birth.as_ref().ok_or_else(||ValueError::invariant("control birth absent"))?.close_demand()}
    /// ♻️ Releases one partial-control construction step on the original retirement source.
    pub fn close_control_birth(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.birth.as_mut().ok_or_else(||ValueError::invariant("control birth absent"))?.close_step(cx)}
    /// 📏 Quotes release of vacant future storage before publication.
    pub fn future_cancel_demand(&self)->Result<RetirementDemand,ValueError>{self.future.cancel_demand()}
    /// ♻️ Releases vacant future storage while the original owners remain outside.
    pub fn cancel_future(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.future.cancel(cx)}
}
