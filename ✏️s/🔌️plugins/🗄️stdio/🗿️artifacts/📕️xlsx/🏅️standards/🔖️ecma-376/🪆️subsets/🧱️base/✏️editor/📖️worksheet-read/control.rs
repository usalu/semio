//! 🔗 Paid birth and close for the revision turn-control owner.
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use super::OriginalWorksheetRead;
use semio_framework_value::{RetirementDemand,RetainedCloneStep,RetainedWorkOutcome,ValueError};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::retirement::allocation_return::{
    shared_uninitialized_demand,shared_uninitialized_work_demand,try_uninitialized_arc_into,
    SharedArcPublication,shared_publication_start,shared_publication_start_demand,
    shared_allocation_bytes,uninitialized_arc_release_demand,release_uninitialized_arc_from,
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::RevisionPollTurn;
use std::{mem::{size_of,ManuallyDrop,MaybeUninit},sync::{Arc,Mutex}};

type Control=Mutex<RevisionPollTurn>;
/// 🏗️ Retains the exact framework-owned uninitialized Arc between construction turns.
pub struct ControlBirth {
    binding:OriginalSourceBinding,lease:(usize,u16,u64),owner:usize,identity:Option<usize>,settled:bool,
    payload:ManuallyDrop<Option<Control>>,resident:ManuallyDrop<Option<Arc<MaybeUninit<Control>>>>,publication:ManuallyDrop<Option<SharedArcPublication<Control>>>,output:ManuallyDrop<Option<Arc<Control>>>,
    unsettled:Option<RetainedCloneProgress>,recovery:Option<RetainedCloneProgress>,
}
impl Drop for ControlBirth{
    fn drop(&mut self){assert!(std::thread::panicking()||self.payload.is_none()&&self.resident.is_none()&&self.publication.is_none()&&self.output.is_none()&&self.unsettled.is_none()&&self.recovery.is_none()&&self.identity.is_none(),"worksheet control birth requires controlled retirement");}
}
impl ControlBirth {
    /// 🎟️ Starts inline storage already admitted by the same original source owner.
    fn from_admitted(source:&OriginalWorksheetRead,cx:&StepContext<'_>)->Result<Self,ValueError>{
        if !source.matches_turn(cx)||!source.current(){return Err(ValueError::invariant("worksheet control source changed"));}
        let lease=source.lease().ok_or_else(||ValueError::invariant("worksheet control lease missing"))?;
        Ok(Self{binding:OriginalSourceBinding::borrow(cx),lease,owner:source.snapshot() as *const _ as usize,identity:None,settled:false,payload:ManuallyDrop::new(Some(Mutex::new(RevisionPollTurn::default()))),resident:ManuallyDrop::new(None),publication:ManuallyDrop::new(None),output:ManuallyDrop::new(None),unsettled:None,recovery:None})
    }
    /// 📏 Quotes the inline owner and its empty control payload.
    pub fn birth_demand()->RetirementDemand{
        RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Control>()+size_of::<bool>()+size_of::<Option<RetainedCloneProgress>>(),depth:1,..Default::default()}
    }
    /// 🎟️ Receives the actual control birth owner under one original-source turn.
    pub fn receive(source:&OriginalWorksheetRead,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("worksheet control birth slot occupied").into());}
        if !source.matches_turn(cx)||!source.current(){return Err(ValueError::invariant("worksheet control source changed").into());}
        let demand=Self::birth_demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|cx,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            let mut owner=Self::from_admitted(source,cx)?;
            owner.unsettled=Some(progress);
            *output=Some(owner);
            Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        if let Some(owner)=output.as_mut(){owner.settled=true;owner.unsettled=None;}
        Ok(output.is_some())
    }
    fn check(&self,source:&OriginalWorksheetRead,cx:&StepContext<'_>)->bool{
        self.binding.matches(cx)&&source.matches_turn(cx)&&source.current()&&source.lease()==Some(self.lease)&&source.snapshot() as *const _ as usize==self.owner
    }
    /// 📍 Reports whether the control was published into its resident slot.
    pub fn is_published(&self)->bool{self.output.is_some()}
    /// ✅ Reports complete retirement of the partial control owner.
    pub fn is_empty(&self)->bool{self.payload.is_none()&&self.resident.is_none()&&self.publication.is_none()&&self.output.is_none()&&self.unsettled.is_none()&&self.recovery.is_none()&&self.identity.is_none()}
    /// 🧾 Reports a physical receipt awaiting original failure recovery.
    pub fn unsettled_receipt(&self)->Option<&RetainedCloneProgress>{self.unsettled.as_ref()}
    /// 📏 Quotes acknowledgement of a previously performed control operation.
    pub fn recovery_demand(&self) -> RetirementDemand {
        if self.settled && self.unsettled.is_none() && self.recovery.is_none() {
            return RetirementDemand::default();
        }
        control_recovery_demand()
    }

    /// 🔁 Settles a refused receipt without repeating its allocation, release or move.
    pub fn recover_for_close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.binding.matches(cx) || !cx.original_retirement_active() {
            return Err(ValueError::invariant("control birth recovery requires original retirement").into());
        }
        if self.recovery_demand().copy_bytes == 0 { return Ok(true); }
        if !recover_control_receipt(&mut self.unsettled, &mut self.recovery, cx)? { return Ok(false); }
        self.settled = true;
        Ok(true)
    }

    /// 📏 Reports one real framework construction phase and its work requirement.
    pub fn demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        if self.output.is_some(){return Ok((RetirementDemand::default(),0));}
        let (mut demand,work)=if let Some(publication)=self.publication.as_ref(){
            let mut demand=publication.next_demand()?;
            demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<SharedArcPublication<Control>>>()+size_of::<Option<usize>>()).ok_or_else(||ValueError::invariant("control publication quote overflow"))?;
            (demand,1)
        }else if self.resident.is_none(){(shared_uninitialized_demand::<Control>()?,shared_uninitialized_work_demand())}
        else{(shared_publication_start_demand::<Control>()?,1)};
        demand.copy_bytes=demand.copy_bytes.checked_add(2*size_of::<Option<RetainedCloneProgress>>()).ok_or_else(||ValueError::invariant("control receipt quote overflow"))?;
        Ok((demand,work))
    }
    /// 🎟️ Uses the original shared-allocation helper; preserves the actual receipt until settled.
    pub fn step(&mut self,source:&OriginalWorksheetRead,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled||!self.check(source,cx){return Err(ValueError::invariant("worksheet control source or birth receipt changed").into());}
        if self.unsettled.is_some(){return Err(ValueError::invariant("worksheet control receipt requires recovery").into());}
        if self.output.is_some(){return Ok(true);}
        let (demand,work)=self.demand()?;
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()<work||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{
            let turn=if let Some(publication)=self.publication.as_mut(){publication.advance(&mut self.output,effect)}
                else if self.resident.is_none(){try_uninitialized_arc_into(&mut self.resident,effect)}
                else{shared_publication_start(&mut self.resident,&mut self.payload,&mut self.publication,effect)};
            if let Ok(step)=&turn.result {
                let mut progress=(*step).progress();
                if progress.copied_items!=0{
                    if self.publication.as_ref().is_some_and(SharedArcPublication::is_empty){
                        drop(self.publication.take());progress.copied_bytes+=size_of::<Option<SharedArcPublication<Control>>>();
                    }
                    if let Some(control)=self.output.as_ref(){self.identity=Some(Arc::as_ptr(control) as usize);progress.copied_bytes+=size_of::<Option<usize>>();}
                    progress.copied_bytes+=2*size_of::<Option<RetainedCloneProgress>>();
                    self.unsettled=Some(progress);
                    return Ok(RetainedCloneStep::Progress(progress));
                }
            }
            turn.result
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:performed})?;
        self.unsettled=None;
        Ok(self.output.is_some())
    }
    /// 📏 Quotes the next partial control birth retirement step.
    pub fn close_demand(&self)->Result<RetirementDemand,ValueError>{
        let recovery=self.recovery_demand();
        if recovery.copy_bytes!=0{return Ok(recovery);}
        if self.output.is_some(){return Err(ValueError::invariant("published control needs its own retirement"));}
        let mut demand=if let Some(publication)=self.publication.as_ref(){
            let mut demand=publication.cancel_demand()?;
            demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<SharedArcPublication<Control>>>()+size_of::<Option<usize>>()).ok_or_else(||ValueError::invariant("control cancellation quote overflow"))?;
            demand
        }else if self.resident.is_some(){uninitialized_arc_release_demand(&self.resident)}
        else if self.payload.is_some(){RetirementDemand{copy_bytes:size_of::<Option<Control>>(),depth:1,..Default::default()}}
        else{return Ok(RetirementDemand::default());};
        demand.copy_bytes=demand.copy_bytes.checked_add(2*size_of::<Option<RetainedCloneProgress>>()).ok_or_else(||ValueError::invariant("control close receipt quote overflow"))?;
        Ok(demand)
    }
    /// ♻️ Returns a partially initialized allocation and payload during original retirement.
    pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active(){return Err(ValueError::invariant("control birth close needs original retirement").into());}
        if !self.binding.matches(cx){return Err(ValueError::invariant("worksheet control retirement source changed").into());}
        if self.recovery_demand().copy_bytes!=0{
            self.recover_for_close(cx)?;
            return Ok(false);
        }
        if self.output.is_some(){return Err(ValueError::invariant("published control needs its own retirement").into());}
        if self.publication.is_some(){
            let demand=self.close_demand()?;
            if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
            let grant=cx.retained_grant();
            let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{
                let turn=self.publication.as_mut().expect("publication").cancel(&mut self.resident,&mut self.payload,effect);
                if let Ok(step)=&turn.result{
                    let mut progress=(*step).progress();
                    if self.publication.as_ref().is_some_and(SharedArcPublication::is_empty){
                        drop(self.publication.take());progress.copied_bytes+=size_of::<Option<SharedArcPublication<Control>>>();
                    }
                    if progress.copied_items!=0{
                        progress.copied_bytes+=2*size_of::<Option<RetainedCloneProgress>>();self.unsettled=Some(progress);
                        return Ok(RetainedCloneStep::Progress(progress));
                    }
                }
                turn.result
            })? else{return Ok(false);};
            receive_original_retained_work(cx,RetainedWorkOutcome{result,work:performed})?;
            self.unsettled=None;
            return Ok(false);
        }
        if self.resident.is_some(){
            let demand=self.close_demand()?;
            if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
            let grant=cx.retained_grant();
            let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{
                let turn=release_uninitialized_arc_from(&mut self.resident,effect);
                if let Ok(step)=&turn.result{
                    let mut progress=(*step).progress();
                    if progress.copied_items!=0{progress.copied_bytes+=2*size_of::<Option<RetainedCloneProgress>>();self.unsettled=Some(progress);return Ok(RetainedCloneStep::Progress(progress));}
                }
                turn.result
            })? else{return Ok(false);};
            receive_original_retained_work(cx,RetainedWorkOutcome{result,work:performed})?;
            self.unsettled=None;
            return Ok(false);
        }
        if self.payload.is_none(){return Ok(true);}
        let demand=self.close_demand()?;let copy=demand.copy_bytes;
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            drop(self.payload.take());
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
            self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;Ok(self.payload.is_none())
    }
    /// 📏 Quotes movement and settlement of the exact published control.
    pub fn output_demand()->RetirementDemand{
        RetirementDemand{copy_bytes:2*size_of::<Option<Arc<Control>>>()+2*size_of::<Option<RetainedCloneProgress>>(),depth:1,..Default::default()}
    }
    /// 📤 Transfers the published control owner during current original work.
    pub fn take_output(&mut self,source:&OriginalWorksheetRead,cx:&mut StepContext<'_>,output:&mut Option<Arc<Control>>)->Result<bool,OriginalTurnFailure>{
        self.transfer_output(source,cx,output,false)
    }
    /// ♻️ Returns a published control even after the Store issuer becomes stale.
    pub fn take_output_for_close(&mut self,source:&OriginalWorksheetRead,cx:&mut StepContext<'_>,output:&mut Option<Arc<Control>>)->Result<bool,OriginalTurnFailure>{
        self.transfer_output(source,cx,output,true)
    }
    fn transfer_output(&mut self,source:&OriginalWorksheetRead,cx:&mut StepContext<'_>,output:&mut Option<Arc<Control>>,closing:bool)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let same=self.binding.matches(cx)&&source.matches_turn(cx)&&source.has_read()&&source.lease()==Some(self.lease)&&source.snapshot() as *const _ as usize==self.owner;
        if !same||closing&&!cx.original_retirement_active()||!closing&&(!self.settled||!source.current()){return Err(ValueError::invariant("worksheet control output source changed").into());}
        if self.unsettled.is_some(){return Err(ValueError::invariant("worksheet control receipt requires recovery").into());}
        if output.is_some(){return Err(ValueError::invariant("control output occupied").into());}
        if self.output.is_none(){return Ok(false);}
        if self.identity.is_none(){return Err(ValueError::invariant("worksheet control identity missing").into());}
        let demand=Self::output_demand();
        let copy=demand.copy_bytes;
        if if closing{cx.retirement_should_yield()}else{cx.is_cancelled()||cx.should_yield()}{return Ok(false);}
        if !cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            *output=self.output.take();
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
            self.unsettled=Some(progress);
            Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        self.unsettled=None;
        Ok(output.is_some())
    }
}

/// 📏 Quotes the additional exact alias admitted for the pinned worker.
pub fn clone_control_demand()->RetirementDemand{
    RetirementDemand{copy_bytes:size_of::<Arc<Control>>()+size_of::<Option<Arc<Control>>>(),depth:1,..Default::default()}
}

/// 🪢 Makes the one extra control alias only on a paid original-source turn.
pub fn clone_control(birth:&ControlBirth,original:&OriginalWorksheetRead,source:&Arc<Control>,output:&mut Option<Arc<Control>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if !birth.check(original,cx)||birth.recovery_demand().copy_bytes!=0||birth.identity!=Some(Arc::as_ptr(source) as usize){return Err(ValueError::invariant("worksheet control alias source changed").into());}
    if output.is_some(){return Err(ValueError::invariant("control alias slot occupied").into());}
    let demand=clone_control_demand();
    let copy=demand.copy_bytes;
    if cx.is_cancelled()||cx.should_yield()||!cx.retained_work_can_enter(demand){return Ok(false);}
    let grant=cx.retained_grant();
    let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
        if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
        *output=Some(Arc::clone(source));
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
    })? else{return Ok(false);};
    receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_some())
}

/// ♻️ Returns both known aliases and then releases their one framework-sized shared allocation.
pub struct ControlClose{binding:OriginalSourceBinding,first:ManuallyDrop<Option<Arc<Control>>>,last:ManuallyDrop<Option<Arc<Control>>>,unsettled:Option<RetainedCloneProgress>,recovery:Option<RetainedCloneProgress>}
impl Drop for ControlClose{
    fn drop(&mut self){assert!(std::thread::panicking()||self.is_empty(),"worksheet control aliases require controlled retirement");}
}
impl ControlClose{
    /// 📏 Quotes retirement custody of the issued control aliases.
    pub fn receive_demand()->RetirementDemand{
        RetirementDemand{
            copy_bytes:2*size_of::<Option<Arc<Control>>>()+size_of::<Option<Self>>()+size_of::<Option<usize>>()+size_of::<Option<RetainedCloneProgress>>(),
            depth:1,..Default::default()
        }
    }
    /// 🎟️ Receives one or two original control aliases under a paid retirement turn.
    pub fn receive(birth:&mut ControlBirth,source:&OriginalWorksheetRead,first:&mut Option<Arc<Control>>,last:&mut Option<Arc<Control>>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active()||birth.recovery_demand().copy_bytes!=0||!birth.binding.matches(cx)||!source.matches_turn(cx)||!source.has_read()||source.lease()!=Some(birth.lease)||source.snapshot() as *const _ as usize!=birth.owner||output.is_some(){return Err(ValueError::invariant("worksheet control close source changed").into());}
        let first_ref=first.as_ref().ok_or_else(||ValueError::invariant("worksheet control alias absent"))?;
        if birth.identity!=Some(Arc::as_ptr(first_ref) as usize){return Err(ValueError::invariant("worksheet control identity changed").into());}
        let expected=if let Some(other)=last.as_ref(){if !Arc::ptr_eq(first_ref,other){return Err(ValueError::invariant("worksheet control aliases differ").into());}2}else{1};
        if Arc::strong_count(first_ref)!=expected||Arc::weak_count(first_ref)!=0{return Err(ValueError::invariant("worksheet control has unreturned aliases").into());}
        let demand=Self::receive_demand();
        let copy=demand.copy_bytes;
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();let binding=OriginalSourceBinding::borrow(cx);
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
            *output=Some(Self{binding,first:ManuallyDrop::new(first.take()),last:ManuallyDrop::new(last.take()),unsettled:Some(progress),recovery:None});
            birth.identity=None;
            Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        if let Some(owner)=output.as_mut(){owner.unsettled=None;}
        Ok(output.is_some())
    }

    /// ✅ Reports whether both retained control aliases have retired.
    pub fn is_empty(&self)->bool{self.first.is_none()&&self.last.is_none()&&self.unsettled.is_none()&&self.recovery.is_none()}
    /// 🧾 Borrows the physical receipt that still requires acknowledgement.
    pub fn unsettled_receipt(&self)->Option<&RetainedCloneProgress>{self.unsettled.as_ref()}

    /// 📏 Quotes recovery or the next physical alias retirement.
    pub fn demand(&self)->RetirementDemand{
        if self.unsettled.is_some()||self.recovery.is_some(){return control_recovery_demand();}
        let final_owner=usize::from(self.first.is_some())+usize::from(self.last.is_some())==1;
        RetirementDemand{copy_bytes:size_of::<Option<Arc<Control>>>()+2*size_of::<Option<RetainedCloneProgress>>(),release_bytes:if final_owner{shared_allocation_bytes::<Control>()}else{0},depth:1,..Default::default()}
    }
    pub fn step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet control retirement source changed").into());}
        if self.unsettled.is_some()||self.recovery.is_some(){
            return Ok(recover_control_receipt(&mut self.unsettled,&mut self.recovery,cx)?&&self.is_empty());
        }
        if self.first.is_none()&&self.last.is_none(){return Ok(true);}
        let owner=self.first.as_ref().or(self.last.as_ref()).expect("control owner");
        let expected=usize::from(self.first.is_some())+usize::from(self.last.is_some());
        if Arc::strong_count(owner)!=expected||Arc::weak_count(owner)!=0{return Err(ValueError::invariant("control alias count changed").into());}
        let demand=self.demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            if self.first.is_some(){drop(self.first.take());}else{drop(self.last.take());}
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()};
            self.unsettled=Some(progress);Ok(RetainedCloneStep::Progress(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;
        Ok(self.first.is_none()&&self.last.is_none())
    }
}

fn control_recovery_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: 3 * size_of::<Option<RetainedCloneProgress>>(), depth: 1, ..Default::default() }
}

fn recover_control_receipt(
    unsettled: &mut Option<RetainedCloneProgress>,
    recovery: &mut Option<RetainedCloneProgress>,
    cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    let demand = control_recovery_demand();
    if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
    let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
        if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        *recovery = Some(progress);
        Ok(RetainedCloneStep::Complete(progress))
    })? else { return Ok(false); };
    if !matches!(receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?, RetainedCloneStep::Complete(_)) {
        return Ok(false);
    }
    *unsettled = None;
    *recovery = None;
    Ok(true)
}
