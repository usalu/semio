//! 🧱️ Map assembly open and recovery steps: the map assembly operations that open, admit and recover the three member stores. See [`super`].

use super::*;

fn advance_member_input<M>(
    admission:&mut DurableOwnedMapMemberAdmissionV1<M>,
    receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    grant:semio_os_store_one_item::ArtifactStoreOneItemGrant,
    cancelled:bool,
)->Result<Option<semio_framework_value::RetainedCloneProgress>,DurableOwnedGroupDecisionError>{
    use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
    use semio_framework_value::native_decoding::NativeReceivingEffectPoll;
    if admission.intake_refused{return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly input retains its original receiving refusal")))}
    if admission.intake_action.is_none(){
        if cancelled{return Ok(None)}
        let (action,demand)=if admission.actor_capture.is_none(){(0,RetirementDemand{copy_bytes:size_of::<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::SharedUtf8>>()+size_of::<semio_framework_value::SharedUtf8>(),depth:1,..Default::default()})}
        else if admission.pages.is_none(){let mut demand=semio_os_store_one_item_publication::ArtifactMutationPages::<M>::directory_demand(1);demand.copy_bytes=size_of::<semio_os_store_one_item_publication::ArtifactMutationPages<M>>()+size_of::<Option<semio_os_store_one_item_publication::ArtifactMutationPages<M>>>();(1,demand)}
        else if let Some(demand)=admission.pages.as_ref().unwrap().next_page_demand(){(2,demand)}
        else if admission.mutation.is_some(){(3,RetirementDemand{copy_bytes:size_of::<M>()+size_of::<Option<M>>(),depth:1,..Default::default()})}
        else{return Ok(None)};
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(None)}
        admission.intake_action=Some(action);admission.intake_demand=Some(demand);
    }
    let action=admission.intake_action.expect("resident input action");
    let demand=admission.intake_demand.expect("resident input demand");
    let (frame,actor,capture,pages,mutation)=(&mut admission.intake_effect,&mut admission.actor,&mut admission.actor_capture,&mut admission.pages,&mut admission.mutation);
    let poll=receiving.receive_effect(demand,1,frame,|_,effect|{
        let result=(||->Result<RetainedCloneStep,ValueError>{
            if demand.capacity_bytes!=0{*effect.actual()=Some(0);}
            if cancelled{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let progress=match action{
                0=>{*capture=Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(std::mem::take(actor)));RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}},
                1=>{let owner=semio_os_store_one_item_publication::ArtifactMutationPages::new(1)?;let bytes=owner.directory_bytes();*pages=Some(owner);*effect.actual()=Some(bytes);RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:bytes,..Default::default()}},
                2=>{let progress=pages.as_mut().ok_or_else(||ValueError::invariant("original mutation pages absent"))?.admit_page(effect.grant())?;*effect.actual()=Some(progress.retained_capacity_bytes);progress},
                3=>{let pages=pages.as_mut().ok_or_else(||ValueError::invariant("original mutation pages absent"))?;let original=mutation.take().ok_or_else(||ValueError::invariant("original mutation absent"))?;if let Err(original)=pages.push(original){*mutation=Some(original);return Err(ValueError::invariant("original mutation page refused its admitted input"))}RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}},
                _=>return Err(ValueError::invariant("unknown original assembly input action")),
            };
            Ok(RetainedCloneStep::Progress(progress))
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()}
    }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
    match poll{
        NativeReceivingEffectPoll::Pending{..}=>Ok(None),
        NativeReceivingEffectPoll::Complete(turn)=>{
            admission.intake_action=None;admission.intake_demand=None;
            match turn.result{Ok(step)=>Ok(Some(step.progress())),Err(failure)=>{let progress=failure.retained_progress();admission.intake_refused=true;admission.intake_failure=Some(failure);Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly input retains its original receiving refusal").with_retained_progress(progress)))}}
        }
    }
}

fn take_input_failure<M>(
    admission:&mut DurableOwnedMapMemberAdmissionV1<M>,
    output:&mut Option<semio_framework_value::native_decoding::NativeReceivingEffectFailure<semio_framework_value::ValueError>>,
    effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,
)->Result<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError>{
    if output.is_some(){return Err(semio_framework_value::ValueError::invariant("assembly input refusal destination remains occupied"))}
    if admission.intake_failure.is_none(){return Ok(None)}
    let demand=semio_framework_value::RetirementDemand{copy_bytes:size_of_val(&admission.intake_failure),depth:1,..Default::default()};
    if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
    *output=admission.intake_failure.take();
    Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
}

fn take_input_actor<M>(
    admission:&mut DurableOwnedMapMemberAdmissionV1<M>,
    output:&mut Option<semio_framework_value::SharedUtf8>,
    effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,
)->Result<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError>{
    if output.is_some(){return Err(semio_framework_value::ValueError::invariant("terminal actor destination remains occupied"))}
    if admission.actor_handed_off{return Ok(None)}
    if admission.actor_capture.is_some()||admission.intake_action.is_some()||admission.intake_refused||admission.pending_receipt.is_some(){return Err(semio_framework_value::ValueError::invariant("terminal actor retains unresolved original intake"))}
    let demand=semio_framework_value::RetirementDemand{copy_bytes:size_of::<semio_framework_value::SharedUtf8>()+size_of::<Option<semio_framework_value::SharedUtf8>>()+size_of::<bool>(),depth:1,..Default::default()};
    if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
    *output=Some(std::mem::take(&mut admission.actor));admission.actor_handed_off=true;
    Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
}

fn admission_effect(
    receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    grant:semio_os_store_one_item::ArtifactStoreOneItemGrant,
    pending:&mut Option<semio_framework_value::RetainedCloneProgress>,
    run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<semio_framework_value::RetainedCloneProgress>,DurableOwnedGroupDecisionError>,
)->Result<Option<semio_framework_value::RetainedCloneProgress>,DurableOwnedGroupDecisionError>{
    if let Some(progress)=*pending{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::invariant("admission retains an unreturned original receipt").with_retained_progress(progress)))}
    let result=quoted_effect_turn(receiving,grant,1,|effect|{let result=run(effect);if let Ok(Some(progress))=&result{*pending=Some(*progress);}result});
    match result{
        Ok(Some(Some(progress)))=>{*pending=None;Ok(Some(progress))},
        Ok(_)=>Ok(None),
        Err(DurableOwnedGroupDecisionError::Retirement(error))=>Err(DurableOwnedGroupDecisionError::Retirement(match *pending{Some(progress)=>error.with_retained_progress(progress),None=>error})),
        Err(error)=>Err(error),
    }
}

/// ♻️ Admits only the selected publication close Work before borrowing its original owner.
fn close_publication_turn<P: Send + Sync + 'static, M: Send + 'static>(
    publication: &mut Option<semio_framework_os_store_one_item_batch::lifted_one_item_publication::ArtifactStoreBatchPublication<P, M>>,
    grant: semio_os_store_one_item::ArtifactStoreOneItemGrant,
    receiving: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
) -> Result<Option<semio_framework_value::RetainedCloneStep>, DurableOwnedGroupDecisionError> {
    let Some(owner) = publication.as_ref() else { return Ok(Some(semio_framework_value::RetainedCloneStep::Complete(Default::default()))) };
    let work = owner.next_close_work(grant.maximum_copy_bytes).map_err(DurableOwnedGroupDecisionError::Retirement)?;
    quoted_effect_turn(receiving, grant, work, |effect| close_assembly_publication(publication, effect))
}

fn preparation_receipt(step:semio_os_store_one_item::ArtifactStoreOneItemAdvance)->Option<semio_framework_value::RetainedCloneProgress>{
    match step{
        semio_os_store_one_item::ArtifactStoreOneItemAdvance::PreparationProgress(_,receipt)|semio_os_store_one_item::ArtifactStoreOneItemAdvance::Published(_,receipt)=>Some(receipt),
        _=>None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🧾️assembly-receipt/🦀️.rs"]
mod assembly_receipt_law;

impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> DurableOwnedThreeStoreMapAssemblyV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: ArtifactPack + ArtifactDsl + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    ParentMutation: DurableStoreMutation<ParentP>,
    DrawingP: ArtifactPack + ArtifactDsl + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    DrawingMutation: DurableStoreMutation<DrawingP>,
    ValueP: ArtifactPack + ArtifactDsl + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    ValueMutation: DurableStoreMutation<ValueP>,
{
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        parent: ArtifactStore<ParentP, ParentMutation>,
        drawing: ArtifactStore<DrawingP, DrawingMutation>,
        value: ArtifactStore<ValueP, ValueMutation>,
        parent_admission: DurableOwnedMapMemberAdmissionV1<ParentMutation>,
        drawing_admission: DurableOwnedMapMemberAdmissionV1<DrawingMutation>,
        value_admission: DurableOwnedMapMemberAdmissionV1<ValueMutation>,
        parent_factory: Arc<dyn semio_os_store_one_item_publication::ArtifactStoreOneItemPreparationFactory<ParentP, ParentMutation>>,
        drawing_factory: Arc<dyn semio_os_store_one_item_publication::ArtifactStoreOneItemPreparationFactory<DrawingP, DrawingMutation>>,
        value_factory: Arc<dyn semio_os_store_one_item_publication::ArtifactStoreOneItemPreparationFactory<ValueP, ValueMutation>>,
        sink: Box<dyn DurableOwnedGroupJournalSinkV1>,
    ) -> Self {
        Self {
            parent: std::mem::ManuallyDrop::new(Some(parent)),
            drawing: std::mem::ManuallyDrop::new(Some(drawing)),
            value: std::mem::ManuallyDrop::new(Some(value)),
            parent_admission: Some(parent_admission),
            drawing_admission: Some(drawing_admission),
            value_admission: Some(value_admission),
            parent_factory: Some(parent_factory),
            drawing_factory: Some(drawing_factory),
            value_factory: Some(value_factory),
            parent_publication: std::mem::ManuallyDrop::new(None),
            drawing_publication: std::mem::ManuallyDrop::new(None),
            value_publication: std::mem::ManuallyDrop::new(None),
            parent_prepared: None,
            drawing_prepared: None,
            value_prepared: None,
            prepared: std::mem::ManuallyDrop::new(None),
            host: std::mem::ManuallyDrop::new(None),
            sink: std::mem::ManuallyDrop::new(Some(sink)),
            phase: DurableOwnedThreeStoreMapAssemblyPhaseV1::AdmittingParent,
            transition_effect:Default::default(),
            transition_failure:None,
            transition_refused:false,
            prepared_birth_started:false,
            issuer_capture_started:false,
            mount_birth_demand:None,
            mount_birth_cancelled:false,
            binding_turn:Default::default(),
            binding_authority_turn:Default::default(),
            binding_retirement_member:0,
            failure: None,
        }
    }

    pub fn phase(&self) -> DurableOwnedThreeStoreMapAssemblyPhaseV1 {
        self.phase
    }

    /// 🔬️ Borrows the retained original Binding causes without consuming their ownership.
    pub fn binding_witness(&self)->String{format!("{} retirement_member={} {} prepared={}",self.binding_turn.witness(),self.binding_retirement_member,self.binding_authority_turn.witness(),self.prepared.as_ref().map_or_else(||"absent".to_owned(),|prepared|format!("decision_plan_phase={} parent_close={} parent_retirement={} {}",prepared.decision_plan_phase,prepared.parent.close_binding_witness(),prepared.parent.prepared_retirement_witness(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES),prepared.decision_identity.witness(DURABLE_OWNED_GROUP_EVENT_MAX_BYTES))))}
    /// 👁️ Reports the original authority child awaiting its paid transfer.
    pub fn binding_authority_child_ready(&self)->bool{self.binding_authority_turn.child_ready()}

    fn advance_closing_transition(&mut self,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,grant:semio_os_store_one_item::ArtifactStoreOneItemGrant)->Result<DurableOwnedThreeStoreMapAssemblyAdvanceV1,DurableOwnedGroupDecisionError>{
        use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
        use semio_framework_value::native_decoding::{NativeReceivingEffectPhase,NativeReceivingEffectPoll};
        if self.transition_refused{return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly transition retains its original receiving refusal")))}
        let demand=RetirementDemand{copy_bytes:size_of::<DurableOwnedThreeStoreMapAssemblyPhaseV1>(),depth:1,..Default::default()};
        if self.transition_effect.phase()==NativeReceivingEffectPhase::Empty&&!semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
        let (phase,frame)=(&mut self.phase,&mut self.transition_effect);
        let poll=receiving.receive_effect(demand,1,frame,|_,effect|{
            let result=(||->Result<RetainedCloneStep,ValueError>{
                if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                *phase=match *phase{DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingValue=>DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingDrawing,DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingDrawing=>DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingParent,DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingParent=>DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingDrawing,DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingDrawing=>DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingValue,DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingValue=>DurableOwnedThreeStoreMapAssemblyPhaseV1::TakingPrepared,_=>return Err(ValueError::invariant("assembly transition changed before its original callback"))};
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })();
            RetainedWorkOutcome{result,work:effect.performed_work()}
        }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
        match poll{NativeReceivingEffectPoll::Pending{..}=>Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked),NativeReceivingEffectPoll::Complete(turn)=>match turn.result{Ok(step)=>{let receipt=step.progress();Ok(if receipt==Default::default(){DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked}else{DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt)})},Err(failure)=>{let progress=failure.retained_progress();self.transition_failure=Some(failure);self.transition_refused=true;Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly transition retains its original receiving refusal").with_retained_progress(progress)))}}}
    }

    fn advance_prepared_birth(&mut self,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,grant:semio_os_store_one_item::ArtifactStoreOneItemGrant)->Result<DurableOwnedThreeStoreMapAssemblyAdvanceV1,DurableOwnedGroupDecisionError>{
        use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
        use semio_framework_value::native_decoding::{NativeReceivingEffectPhase,NativeReceivingEffectPoll};
        if self.transition_refused{return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly transition retains its original receiving refusal")))}
        let copy=size_of::<DurableOwnedThreeStorePreparedV1<ParentP,ParentMutation,DrawingP,DrawingMutation,ValueP,ValueMutation>>().checked_add(size_of::<DurableOwnedThreeStoreMapAssemblyPhaseV1>()).ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
        if self.transition_effect.phase()==NativeReceivingEffectPhase::Empty&&!semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
        self.prepared_birth_started=true;
        let (phase,frame,parent,drawing,value,prepared)=(&mut self.phase,&mut self.transition_effect,&mut self.parent_prepared,&mut self.drawing_prepared,&mut self.value_prepared,&mut self.prepared);
        let poll=receiving.receive_effect(demand,1,frame,|_,effect|{
            let result=(||->Result<RetainedCloneStep,ValueError>{
                if parent.is_none()||drawing.is_none()||value.is_none()||prepared.is_some(){return Err(ValueError::invariant("assembly prepared birth lost an original owner"))}
                if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                **prepared=Some(DurableOwnedThreeStorePreparedV1{parent:parent.take().unwrap(),drawing:drawing.take().unwrap(),value:value.take().unwrap(),decision:None,decision_pack:None,binding_step:0,decision_plan_phase:0,decision_packet_hash:None,decision_identity:Default::default(),issuers_captured:false,decision_retirement:None,decision_pack_retirement:None,retirement_progress:Default::default(),#[cfg(feature="deflate")]decision_encoding:Default::default()});
                *phase=DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingValue;
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
            })();RetainedWorkOutcome{result,work:effect.performed_work()}
        }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
        match poll{NativeReceivingEffectPoll::Pending{..}=>Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked),NativeReceivingEffectPoll::Complete(turn)=>{self.prepared_birth_started=false;match turn.result{Ok(step)=>{let receipt=step.progress();Ok(if receipt==Default::default(){DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked}else{DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt)})},Err(failure)=>{let progress=failure.retained_progress();self.transition_failure=Some(failure);self.transition_refused=true;Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly prepared birth retains its original receiving refusal").with_retained_progress(progress)))}}}}
    }

    fn advance_issuer_capture(&mut self,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,grant:semio_os_store_one_item::ArtifactStoreOneItemGrant)->Result<DurableOwnedThreeStoreMapAssemblyAdvanceV1,DurableOwnedGroupDecisionError>{
        use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
        use semio_framework_value::native_decoding::{NativeReceivingEffectPhase,NativeReceivingEffectPoll};
        if self.transition_refused{return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly transition retains its original receiving refusal")))}
        let copy=3*(size_of::<Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<ParentMutation>>>()+size_of::<Arc<dyn semio_framework_value::SnapshotRetirementFactory<ParentP>>>())+size_of::<bool>();
        let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
        if self.transition_effect.phase()==NativeReceivingEffectPhase::Empty&&!semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
        self.issuer_capture_started=true;
        let (frame,prepared,parent,drawing,value)=(&mut self.transition_effect,&mut self.prepared,&self.parent,&self.drawing,&self.value);
        let poll=receiving.receive_effect(demand,1,frame,|_,effect|{
            let result=(||->Result<RetainedCloneStep,ValueError>{
                let prepared=prepared.as_mut().ok_or_else(||ValueError::invariant("issuer capture lost prepared owner"))?;
                let parent=parent.as_ref().ok_or_else(||ValueError::invariant("issuer capture lost parent Store"))?;let drawing=drawing.as_ref().ok_or_else(||ValueError::invariant("issuer capture lost drawing Store"))?;let value=value.as_ref().ok_or_else(||ValueError::invariant("issuer capture lost value Store"))?;
                if parent.owners.mutation_retirement_factory.is_none()||parent.owners.snapshot_retirement_factory.is_none()||drawing.owners.mutation_retirement_factory.is_none()||drawing.owners.snapshot_retirement_factory.is_none()||value.owners.mutation_retirement_factory.is_none()||value.owners.snapshot_retirement_factory.is_none(){return Err(ValueError::invariant("issuer capture lacks an original Store issuer"))}
                if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                let mut progress=RetainedCloneProgress::default();
                macro_rules! capture {($member:expr,$store:expr)=>{{let receipt=$member.capture_issuers(&$store.parts_ref(),effect.grant()).map_err(|_|ValueError::invariant("issuer capture retained a refused owner").with_retained_progress(progress))?.ok_or_else(||ValueError::invariant("issuer capture changed after admission").with_retained_progress(progress))?;progress.copied_items=1;progress.copied_bytes+=receipt.copied_bytes;progress.retained_capacity_bytes+=receipt.retained_capacity_bytes;progress.released_bytes+=receipt.released_bytes;}};}
                capture!(prepared.parent,parent);capture!(prepared.drawing,drawing);capture!(prepared.value,value);prepared.issuers_captured=true;progress.copied_items=1;progress.copied_bytes+=size_of::<bool>();Ok(RetainedCloneStep::Progress(progress))
            })();RetainedWorkOutcome{result,work:effect.performed_work()}
        }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
        match poll{NativeReceivingEffectPoll::Pending{..}=>Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked),NativeReceivingEffectPoll::Complete(turn)=>{self.issuer_capture_started=false;match turn.result{Ok(step)=>{let receipt=step.progress();Ok(if receipt==Default::default(){DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked}else{DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt)})},Err(failure)=>{let progress=failure.retained_progress();self.transition_failure=Some(failure);self.transition_refused=true;Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly issuer capture retains its original receiving refusal").with_retained_progress(progress)))}}}}
    }

    fn advance_mount_birth(&mut self,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,grant:semio_os_store_one_item::ArtifactStoreOneItemGrant)->Result<DurableOwnedThreeStoreMapAssemblyAdvanceV1,DurableOwnedGroupDecisionError>{
        use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
        use semio_framework_value::native_decoding::NativeReceivingEffectPoll;
        if self.transition_refused{return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly transition retains its original receiving refusal")))}
        if self.mount_birth_demand.is_none(){
            let prepared=self.prepared.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
            let hash=prepared.decision.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?.decision_sha256.len();
            let copy=size_of::<DurableOwnedThreeStoreBoundV1<ParentP,ParentMutation,DrawingP,DrawingMutation,ValueP,ValueMutation>>().checked_add(size_of::<DurableOwnedThreeStoreCommitV1<ParentP,ParentMutation,DrawingP,DrawingMutation,ValueP,ValueMutation>>()).and_then(|n|n.checked_add(size_of::<DurableOwnedMapCommitHostV1<ParentP,ParentMutation,DrawingP,DrawingMutation,ValueP,ValueMutation>>())).and_then(|n|n.checked_add(hash)).and_then(|n|n.checked_add(size_of::<DurableOwnedThreeStoreMapAssemblyPhaseV1>())).ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
            let capacity=hash.checked_add(semio_os_vcs::ArtifactGroupVisibilityOwner::allocation_bytes()).ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
            let demand=RetirementDemand{copy_bytes:copy,capacity_bytes:capacity,depth:1,..Default::default()};
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
            self.mount_birth_demand=Some(demand);
        }
        let demand=self.mount_birth_demand.unwrap();
        let (phase,frame,prepared_slot,parent,drawing,value,sink,host,cancelled)=(&mut self.phase,&mut self.transition_effect,&mut self.prepared,&mut self.parent,&mut self.drawing,&mut self.value,&mut self.sink,&mut self.host,&self.mount_birth_cancelled);
        let poll=receiving.receive_effect(demand,1,frame,|_,effect|{
            let result=(||->Result<RetainedCloneStep,ValueError>{
                if *cancelled{return Ok(RetainedCloneStep::Progress(Default::default()))}
                let prepared=prepared_slot.as_mut().ok_or_else(||ValueError::invariant("mounted birth lost prepared owner"))?;
                if prepared.binding_step!=15||prepared.decision.is_none()||prepared.decision_pack.is_none()||prepared.parent.bound().is_none()||prepared.drawing.bound().is_none()||prepared.value.bound().is_none()||parent.is_none()||drawing.is_none()||value.is_none()||sink.is_none()||host.is_some(){return Err(ValueError::invariant("mounted birth lost an original input"))}
                if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                let (bound,_)=prepared.take_bound(effect.grant()).map_err(|_|ValueError::invariant("mounted birth could not transfer bound owners"))?.ok_or_else(||ValueError::invariant("mounted birth grant changed after admission"))?;
                let coordinator=match bound.begin_retained_commit(){Ok(owner)=>owner,Err((_,bound))=>{if prepared.parent.restore_bound(bound.parent).is_err()||prepared.drawing.restore_bound(bound.drawing).is_err()||prepared.value.restore_bound(bound.value).is_err(){unreachable!("validated mounted birth restores empty member slots")}prepared.decision=Some(bound.decision);prepared.decision_pack=bound.decision_pack;return Err(ValueError::invariant("mounted birth retained its refused bound owner"));}};
                drop(prepared_slot.take());
                let mounted=coordinator.mount_map(parent.take().unwrap(),drawing.take().unwrap(),value.take().unwrap(),sink.take().unwrap());
                **host=Some(mounted);*phase=DurableOwnedThreeStoreMapAssemblyPhaseV1::Mounted;*effect.actual()=Some(demand.capacity_bytes);
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()}))
            })();RetainedWorkOutcome{result,work:effect.performed_work()}
        }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
        match poll{NativeReceivingEffectPoll::Pending{..}=>Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked),NativeReceivingEffectPoll::Complete(turn)=>{self.mount_birth_demand=None;match turn.result{Ok(step)=>{let receipt=step.progress();if self.mount_birth_cancelled{self.mount_birth_cancelled=false;if let Some(host)=self.host.as_mut(){host.cancel();}else{self.fail(DurableOwnedThreeStoreMapAssemblyFailureV1::Cancelled);}}Ok(if receipt==Default::default(){DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked}else{DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt)})},Err(failure)=>{let progress=failure.retained_progress();self.transition_failure=Some(failure);self.transition_refused=true;Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"mounted birth retains its original receiving refusal").with_retained_progress(progress)))}}}}
    }

    /// 🧳️ Transfers the original compound transition refusal into a funded resident slot.
    pub fn take_transition_failure_into(&mut self,output:&mut Option<semio_framework_value::native_decoding::NativeReceivingEffectFailure<semio_framework_value::ValueError>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError>{
        if output.is_some(){return Err(semio_framework_value::ValueError::invariant("assembly transition refusal destination remains occupied"))}
        if self.transition_failure.is_none(){return Ok(None)}
        let demand=semio_framework_value::RetirementDemand{copy_bytes:size_of_val(&self.transition_failure),depth:1,..Default::default()};
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
        *output=self.transition_failure.take();
        Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }

    /// 🧾️ Returns the resident receipt only after its original Source post has been resolved.
    pub fn take_pending_admission_receipt(&mut self,role:&str)->Option<semio_framework_value::RetainedCloneProgress>{
        match role{PARENT_ROLE=>self.parent_admission.as_mut()?.pending_receipt.take(),DRAWING_ROLE=>self.drawing_admission.as_mut()?.pending_receipt.take(),VALUE_ROLE=>self.value_admission.as_mut()?.pending_receipt.take(),_=>None}
    }

    /// 🧳️ Transfers the original compound input refusal into a funded resident destination.
    pub fn take_admission_failure_into(&mut self,role:&str,output:&mut Option<semio_framework_value::native_decoding::NativeReceivingEffectFailure<semio_framework_value::ValueError>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError>{
        match role{PARENT_ROLE=>match self.parent_admission.as_mut(){Some(owner)=>take_input_failure(owner,output,effect),None=>Ok(None)},DRAWING_ROLE=>match self.drawing_admission.as_mut(){Some(owner)=>take_input_failure(owner,output,effect),None=>Ok(None)},VALUE_ROLE=>match self.value_admission.as_mut(){Some(owner)=>take_input_failure(owner,output,effect),None=>Ok(None)},_=>Err(semio_framework_value::ValueError::invariant("unknown assembly input role"))}
    }

    /// 🛑️ Records the first failure and enters the three-publication close sequence. A repeated
    /// failure — every `cancel()` a maintenance driver issues before its bounded turn — must never
    /// rewind that sequence, or the close cursor restarts at the value publication on every turn and
    /// the parent publication is never reached.
    fn fail(&mut self, failure: DurableOwnedThreeStoreMapAssemblyFailureV1) {
        if self.failure.is_none() {
            self.failure = Some(failure);
        }
        if self.mount_birth_demand.is_some(){self.mount_birth_cancelled=true;return;}
        if !self.parent_admission.as_ref().is_some_and(|owner|owner.intake_action==Some(4)){self.parent_factory = None;}
        if !self.drawing_admission.as_ref().is_some_and(|owner|owner.intake_action==Some(4)){self.drawing_factory = None;}
        if !self.value_admission.as_ref().is_some_and(|owner|owner.intake_action==Some(4)){self.value_factory = None;}
        if let Some(publication) = self.parent_publication.as_mut() {
            publication.begin_close();
        }
        if let Some(publication) = self.drawing_publication.as_mut() {
            publication.begin_close();
        }
        if let Some(publication) = self.value_publication.as_mut() {
            publication.begin_close();
        }
        if self.transition_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty && !matches!(self.phase, DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingValue | DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingDrawing | DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingParent) {
            self.phase = DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingValue;
        }
    }

    pub fn cancel(&mut self) -> bool {
        if self.mount_birth_demand.is_some(){self.mount_birth_cancelled=true;return true;}
        match self.phase {
            DurableOwnedThreeStoreMapAssemblyPhaseV1::Mounted => self.host.as_mut().is_some_and(DurableOwnedMapCommitHostV1::cancel),
            DurableOwnedThreeStoreMapAssemblyPhaseV1::Terminal | DurableOwnedThreeStoreMapAssemblyPhaseV1::Empty => false,
            _ => {
                self.fail(DurableOwnedThreeStoreMapAssemblyFailureV1::Cancelled);
                true
            }
        }
    }

    pub fn advance(&mut self, body:usize, grant: semio_os_store_one_item::ArtifactStoreOneItemGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<DurableOwnedThreeStoreMapAssemblyAdvanceV1, DurableOwnedGroupDecisionError> {
        if !grant.permits_one() {
            return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked);
        }
        if self.binding_turn.refused(){return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly binding retains its original encoding refusal")))}
        if self.binding_retirement_member!=0{
            let prepared=self.prepared.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
            let owner=match self.binding_retirement_member{1=>prepared.parent.selected_prepared_retirement(),2=>prepared.drawing.selected_prepared_retirement(),3=>prepared.value.selected_prepared_retirement(),_=>None}.ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
            let receipt=self.binding_authority_turn.advance(owner,grant.retained_grant(),receiving).map_err(DurableOwnedGroupDecisionError::Retirement)?;
            if self.binding_authority_turn.empty(){self.binding_retirement_member=0;}
            return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|progress|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,progress)));
        }
        if !self.binding_authority_turn.empty(){
            let prepared=self.prepared.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
            let owner=match prepared.decision_plan_phase{0=>prepared.parent.selected_previous_authority(),1=>prepared.drawing.selected_previous_authority(),2=>prepared.value.selected_previous_authority(),_=>None}.ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
            let receipt=self.binding_authority_turn.advance(owner,grant.retained_grant(),receiving).map_err(DurableOwnedGroupDecisionError::Retirement)?;
            return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|progress|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,progress)));
        }
        if self.issuer_capture_started{return self.advance_issuer_capture(receiving,grant)}
        if self.mount_birth_demand.is_some(){return self.advance_mount_birth(receiving,grant)}
        if self.prepared_birth_started{return self.advance_prepared_birth(receiving,grant)}
        if self.transition_refused||self.transition_effect.phase()!=semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty{return self.advance_closing_transition(receiving,grant)}
        if self.failure.is_some()&&!matches!(self.phase,DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingValue|DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingDrawing|DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingParent|DurableOwnedThreeStoreMapAssemblyPhaseV1::Mounted|DurableOwnedThreeStoreMapAssemblyPhaseV1::Terminal|DurableOwnedThreeStoreMapAssemblyPhaseV1::Empty){self.phase=DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingValue;}
        let cancelled=self.failure.is_some();
        macro_rules! admit_member_store {
            ($admission:ident,$store:ident,$factory:ident,$publication:ident,$next:ident)=>{{
                use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome,ValueError};
                use semio_framework_value::native_decoding::NativeReceivingEffectPoll;
                let store=self.$store.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                let factory=self.$factory.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                let admission=self.$admission.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                if admission.intake_refused{return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly input retains its original receiving refusal")))}
                if admission.intake_action.is_none(){
                    if cancelled{return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
                    let demand=store.apply_batch_birth_demand(admission.pages.is_some(),factory).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                    if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
                    admission.intake_action=Some(4);admission.intake_demand=Some(demand);
                }
                let demand=admission.intake_demand.ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                let (operation,generation,revision)=(admission.operation,admission.expected_generation,admission.expected_revision);
                let (frame,actor,pages)=(&mut admission.intake_effect,&mut admission.actor_capture,&mut admission.pages);
                let output=&mut self.$publication;
                let poll=receiving.receive_effect(demand,1,frame,|_,effect|{
                    let result=(||->Result<RetainedCloneStep,ValueError>{
                        *effect.actual()=Some(0);
                        if cancelled||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                        match store.admit_apply_batch_with_pages(operation,generation,revision,actor,&mut Vec::new(),pages,semio_os_store_space_schema::HistoryLane::Document,Some(factory),&mut None,None,None,false,effect.grant())?{
                            Some((publication,receipt))=>{**output=Some(publication);*effect.actual()=Some(receipt.retained_capacity_bytes);Ok(RetainedCloneStep::Progress(receipt))},
                            None=>Ok(RetainedCloneStep::Progress(Default::default())),
                        }
                    })();
                    RetainedWorkOutcome{result,work:effect.performed_work()}
                }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                match poll{
                    NativeReceivingEffectPoll::Pending{..}=>return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked),
                    NativeReceivingEffectPoll::Complete(turn)=>{
                        admission.intake_action=None;admission.intake_demand=None;
                        let receipt=match turn.result{Ok(step)=>step.progress(),Err(failure)=>{let progress=failure.retained_progress();admission.intake_refused=true;admission.intake_failure=Some(failure);return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly Store admission retains its original receiving refusal").with_retained_progress(progress)))}};
                        if self.$publication.is_some(){self.$admission=None;self.$factory=None;if cancelled{self.$publication.as_mut().unwrap().begin_close();}else{self.phase=DurableOwnedThreeStoreMapAssemblyPhaseV1::$next;}}
                        else if cancelled{self.$factory=None;}
                        return Ok(if receipt==Default::default(){DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked}else{DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt)});
                    }
                }
            }}
        }
        if self.parent_admission.as_ref().is_some_and(|admission|admission.intake_action==Some(4)){admit_member_store!(parent_admission,parent,parent_factory,parent_publication,AdmittingDrawing);}
        if self.parent_admission.as_ref().is_some_and(|admission|admission.intake_action.is_some()){
            let progress=advance_member_input(self.parent_admission.as_mut().unwrap(),receiving,grant,cancelled)?;
            return Ok(match progress{Some(receipt)if receipt!=Default::default()=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt),_=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked});
        }
        if self.drawing_admission.as_ref().is_some_and(|admission|admission.intake_action==Some(4)){admit_member_store!(drawing_admission,drawing,drawing_factory,drawing_publication,AdmittingValue);}
        if self.drawing_admission.as_ref().is_some_and(|admission|admission.intake_action.is_some()){
            let progress=advance_member_input(self.drawing_admission.as_mut().unwrap(),receiving,grant,cancelled)?;
            return Ok(match progress{Some(receipt)if receipt!=Default::default()=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt),_=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked});
        }
        if self.value_admission.as_ref().is_some_and(|admission|admission.intake_action==Some(4)){admit_member_store!(value_admission,value,value_factory,value_publication,PreparingParent);}
        if self.value_admission.as_ref().is_some_and(|admission|admission.intake_action.is_some()){
            let progress=advance_member_input(self.value_admission.as_mut().unwrap(),receiving,grant,cancelled)?;
            return Ok(match progress{Some(receipt)if receipt!=Default::default()=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt),_=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked});
        }
        match self.phase {
            DurableOwnedThreeStoreMapAssemblyPhaseV1::AdmittingParent => {
                let admission=self.parent_admission.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                if admission.intake_refused{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly input retains its original receiving refusal")))}
                if let Some(progress)=admission.pending_receipt{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::invariant("admission retains an unreturned original receipt").with_retained_progress(progress)))}
                if self.parent_publication.is_some(){self.parent_admission=None;self.parent_factory=None;self.phase=DurableOwnedThreeStoreMapAssemblyPhaseV1::AdmittingDrawing;return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Progress(self.phase));}
                if admission.intake_action.is_some()||admission.actor_capture.is_none()||admission.pages.is_none()||admission.pages.as_ref().and_then(|pages|pages.next_page_demand()).is_some()||admission.mutation.is_some(){
                    let receipt=advance_member_input(admission,receiving,grant,false)?;
                    return Ok(match receipt{Some(progress)if progress!=Default::default()=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,progress),_=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked});
                }
                admit_member_store!(parent_admission,parent,parent_factory,parent_publication,AdmittingDrawing);
            }
            DurableOwnedThreeStoreMapAssemblyPhaseV1::AdmittingDrawing => {
                let admission=self.drawing_admission.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                if admission.intake_refused{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly input retains its original receiving refusal")))}
                if let Some(progress)=admission.pending_receipt{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::invariant("admission retains an unreturned original receipt").with_retained_progress(progress)))}
                if self.drawing_publication.is_some(){self.drawing_admission=None;self.drawing_factory=None;self.phase=DurableOwnedThreeStoreMapAssemblyPhaseV1::AdmittingValue;return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Progress(self.phase));}
                if admission.intake_action.is_some()||admission.actor_capture.is_none()||admission.pages.is_none()||admission.pages.as_ref().and_then(|pages|pages.next_page_demand()).is_some()||admission.mutation.is_some(){
                    let receipt=advance_member_input(admission,receiving,grant,false)?;
                    return Ok(match receipt{Some(progress)if progress!=Default::default()=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,progress),_=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked});
                }
                admit_member_store!(drawing_admission,drawing,drawing_factory,drawing_publication,AdmittingValue);
            }
            DurableOwnedThreeStoreMapAssemblyPhaseV1::AdmittingValue => {
                let admission=self.value_admission.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                if admission.intake_refused{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly input retains its original receiving refusal")))}
                if let Some(progress)=admission.pending_receipt{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::invariant("admission retains an unreturned original receipt").with_retained_progress(progress)))}
                if self.value_publication.is_some(){self.value_admission=None;self.value_factory=None;self.phase=DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingParent;return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Progress(self.phase));}
                if admission.intake_action.is_some()||admission.actor_capture.is_none()||admission.pages.is_none()||admission.pages.as_ref().and_then(|pages|pages.next_page_demand()).is_some()||admission.mutation.is_some(){
                    let receipt=advance_member_input(admission,receiving,grant,false)?;
                    return Ok(match receipt{Some(progress)if progress!=Default::default()=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,progress),_=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked});
                }
                admit_member_store!(value_admission,value,value_factory,value_publication,PreparingParent);
            }
            DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingParent => {
                if self.parent_publication.as_ref().is_some_and(|publication|publication.phase()==semio_os_store_one_item::ArtifactStoreOneItemPublicationPhase::Publishing){return self.advance_closing_transition(receiving,grant)}
                let store = self.parent.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                let publication = self.parent_publication.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                match store.advance_apply_batch(publication, body, grant,receiving) {
                    Ok(semio_os_store_one_item_publication::ArtifactStoreOneItemAdvance::Blocked)=> return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked),
                    Ok(semio_os_store_one_item_publication::ArtifactStoreOneItemAdvance::PreparationRefused)=>{let progress=publication.preparation_refusal_progress();let reason=publication.fault().unwrap_or("member preparation refused").to_owned();self.fail(DurableOwnedThreeStoreMapAssemblyFailureV1::Preparation{role:PARENT_ROLE,reason});return Ok(match progress{Some(receipt)=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt),None=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::Progress(self.phase)});},
                    Ok(step) if preparation_receipt(step).is_some()=>{let receipt=preparation_receipt(step).unwrap();return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt));}
                    Ok(_) if publication.phase() == semio_os_store_one_item::ArtifactStoreOneItemPublicationPhase::Publishing => {} ,
                    Ok(_) => {}
                    Err(error) => self.fail(DurableOwnedThreeStoreMapAssemblyFailureV1::Preparation { role: PARENT_ROLE, reason: error.to_string() }),
                }
            }
            DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingDrawing => {
                if self.drawing_publication.as_ref().is_some_and(|publication|publication.phase()==semio_os_store_one_item::ArtifactStoreOneItemPublicationPhase::Publishing){return self.advance_closing_transition(receiving,grant)}
                let store = self.drawing.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                let publication = self.drawing_publication.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                match store.advance_apply_batch(publication, body, grant,receiving) {
                    Ok(semio_os_store_one_item_publication::ArtifactStoreOneItemAdvance::Blocked)=> return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked),
                    Ok(semio_os_store_one_item_publication::ArtifactStoreOneItemAdvance::PreparationRefused)=>{let progress=publication.preparation_refusal_progress();let reason=publication.fault().unwrap_or("member preparation refused").to_owned();self.fail(DurableOwnedThreeStoreMapAssemblyFailureV1::Preparation{role:DRAWING_ROLE,reason});return Ok(match progress{Some(receipt)=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt),None=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::Progress(self.phase)});},
                    Ok(step) if preparation_receipt(step).is_some()=>{let receipt=preparation_receipt(step).unwrap();return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt));}
                    Ok(_) if publication.phase() == semio_os_store_one_item::ArtifactStoreOneItemPublicationPhase::Publishing => {} ,
                    Ok(_) => {}
                    Err(error) => self.fail(DurableOwnedThreeStoreMapAssemblyFailureV1::Preparation { role: DRAWING_ROLE, reason: error.to_string() }),
                }
            }
            DurableOwnedThreeStoreMapAssemblyPhaseV1::PreparingValue => {
                if self.value_publication.as_ref().is_some_and(|publication|publication.phase()==semio_os_store_one_item::ArtifactStoreOneItemPublicationPhase::Publishing){return self.advance_closing_transition(receiving,grant)}
                let store = self.value.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                let publication = self.value_publication.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                match store.advance_apply_batch(publication, body, grant,receiving) {
                    Ok(semio_os_store_one_item_publication::ArtifactStoreOneItemAdvance::Blocked)=> return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked),
                    Ok(semio_os_store_one_item_publication::ArtifactStoreOneItemAdvance::PreparationRefused)=>{let progress=publication.preparation_refusal_progress();let reason=publication.fault().unwrap_or("member preparation refused").to_owned();self.fail(DurableOwnedThreeStoreMapAssemblyFailureV1::Preparation{role:VALUE_ROLE,reason});return Ok(match progress{Some(receipt)=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt),None=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::Progress(self.phase)});},
                    Ok(step) if preparation_receipt(step).is_some()=>{let receipt=preparation_receipt(step).unwrap();return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt));}
                    Ok(_) if publication.phase() == semio_os_store_one_item::ArtifactStoreOneItemPublicationPhase::Publishing => {} ,
                    Ok(_) => {}
                    Err(error) => self.fail(DurableOwnedThreeStoreMapAssemblyFailureV1::Preparation { role: VALUE_ROLE, reason: error.to_string() }),
                }
            }
            DurableOwnedThreeStoreMapAssemblyPhaseV1::TakingPrepared => {
                macro_rules! take_member { ($prepared:ident,$publication:ident) => { if self.$prepared.is_none(){let(original,receipt)=take_assembly_prepared(&mut self.$publication,grant,receiving)?;if let Some(original)=original{self.$prepared=Some(DurableStorePreparedOwnerV1::original(original));}return Ok(if receipt==Default::default(){DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked}else{DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt)});}}; }
                take_member!(parent_prepared,parent_publication);
                take_member!(drawing_prepared,drawing_publication);
                take_member!(value_prepared,value_publication);
                return self.advance_prepared_birth(receiving,grant);
            }
            DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingValue => {
                if self.value_publication.is_none(){return self.advance_closing_transition(receiving,grant)}
                let step=close_publication_turn(&mut self.value_publication,grant,receiving)?;
                return Ok(match step{Some(step)if step.progress()!=Default::default()=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,step.progress()),_=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked});
            }
            DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingDrawing => {
                if self.drawing_publication.is_none(){return self.advance_closing_transition(receiving,grant)}
                let step=close_publication_turn(&mut self.drawing_publication,grant,receiving)?;
                return Ok(match step{Some(step)if step.progress()!=Default::default()=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,step.progress()),_=>DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked});
            }
            DurableOwnedThreeStoreMapAssemblyPhaseV1::ClosingParent => {
                let step=close_publication_turn(&mut self.parent_publication,grant,receiving)?;
                let Some(step)=step else{return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)};
                if step.progress()!=Default::default(){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,step.progress()));}
                if matches!(step,semio_framework_value::RetainedCloneStep::Complete(_)) {
                    if self.failure.is_some() {
                                                if let Some(owner) = self.parent_prepared.as_mut() { let work=owner.next_retire_binding_member_work(grant.maximum_copy_bytes)?; let ran=quoted_effect_turn(receiving, grant, work, |effect| retire_binding_member(owner, &mut self.parent.as_mut().unwrap().parts(), effect))?; if ran!=Some(true) { return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,if ran.is_some(){owner.retirement_progress}else{Default::default()})); } self.parent_prepared = None; return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Progress(self.phase)); }
                        if let Some(owner) = self.drawing_prepared.as_mut() { let work=owner.next_retire_binding_member_work(grant.maximum_copy_bytes)?; let ran=quoted_effect_turn(receiving, grant, work, |effect| retire_binding_member(owner, &mut self.drawing.as_mut().unwrap().parts(), effect))?; if ran!=Some(true) { return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,if ran.is_some(){owner.retirement_progress}else{Default::default()})); } self.drawing_prepared = None; return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Progress(self.phase)); }
                        if let Some(owner) = self.value_prepared.as_mut() { let work=owner.next_retire_binding_member_work(grant.maximum_copy_bytes)?; let ran=quoted_effect_turn(receiving, grant, work, |effect| retire_binding_member(owner, &mut self.value.as_mut().unwrap().parts(), effect))?; if ran!=Some(true) { return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,if ran.is_some(){owner.retirement_progress}else{Default::default()})); } self.value_prepared = None; return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Progress(self.phase)); }
                        if let Some(prepared) = self.prepared.as_mut() {
                            if prepared.decision_identity.ready()&&prepared.decision_encoding.terminal_is_empty(){
                                let (member,owner)=if !prepared.parent.originals_empty(){(1,prepared.parent.selected_prepared_retirement())}else if !prepared.drawing.originals_empty(){(2,prepared.drawing.selected_prepared_retirement())}else if !prepared.value.originals_empty(){(3,prepared.value.selected_prepared_retirement())}else{(0,None)};
                                if let Some(owner)=owner{if !owner.terminal_is_empty(){self.binding_retirement_member=member;let receipt=self.binding_authority_turn.advance(owner,grant.retained_grant(),receiving).map_err(DurableOwnedGroupDecisionError::Retirement)?;if self.binding_authority_turn.empty(){self.binding_retirement_member=0;}return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|progress|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,progress)));}}
                            }
                            if !prepared.retire_originals_step(self.parent.as_mut().unwrap(), self.drawing.as_mut().unwrap(), self.value.as_mut().unwrap(), grant, receiving)? { return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,prepared.retirement_progress)); }
                        }
                        if let Some(admission)=self.parent_admission.as_mut(){
                            if admission.intake_refused{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly input retains its original receiving refusal")))}
                            if let Some(progress)=admission.pending_receipt{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::invariant("admission retains an unreturned original receipt").with_retained_progress(progress)))}
                            if let Some(pages)=admission.pages.as_mut(){
                                if !pages.is_empty(){let (pending,slot)=(&mut admission.pending_receipt,&mut admission.mutation);let receipt=admission_effect(receiving,grant,pending,|effect|pages.return_single(slot,effect).map_err(DurableOwnedGroupDecisionError::Retirement))?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));}
                                if !pages.terminal_is_empty(){let pending=&mut admission.pending_receipt;let receipt=admission_effect(receiving,grant,pending,|effect|{let p=pages.close_empty_step(effect).map_err(DurableOwnedGroupDecisionError::Retirement)?;Ok((p!=Default::default()).then_some(p))})?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));}
                                let demand=semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<semio_os_store_one_item_publication::ArtifactMutationPages<ParentMutation>>>(),depth:1,..Default::default()};
                                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
                                let (pending,slot)=(&mut admission.pending_receipt,&mut admission.pages);let receipt=admission_effect(receiving,grant,pending,|effect|{if effect.remaining_work_units().map_err(DurableOwnedGroupDecisionError::Retirement)?<1||!effect.performed(1).map_err(DurableOwnedGroupDecisionError::Retirement)?{return Ok(None)}*slot=None;Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));
                            }
                            if admission.actor_capture.is_some(){
                                let demand=semio_framework_value::RetirementDemand{copy_bytes:size_of::<semio_framework_value::SharedUtf8>()+size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::SharedUtf8>>>(),depth:1,..Default::default()};
                                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
                                let (pending,actor,capture)=(&mut admission.pending_receipt,&mut admission.actor,&mut admission.actor_capture);let receipt=admission_effect(receiving,grant,pending,|effect|{if effect.remaining_work_units().map_err(DurableOwnedGroupDecisionError::Retirement)?<1||!effect.performed(1).map_err(DurableOwnedGroupDecisionError::Retirement)?{return Ok(None)}*actor=capture.as_mut().unwrap().take_original().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;*capture=None;Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));
                            }
                        }
                        if let Some(admission)=self.drawing_admission.as_mut(){
                            if admission.intake_refused{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly input retains its original receiving refusal")))}
                            if let Some(progress)=admission.pending_receipt{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::invariant("admission retains an unreturned original receipt").with_retained_progress(progress)))}
                            if let Some(pages)=admission.pages.as_mut(){
                                if !pages.is_empty(){let (pending,slot)=(&mut admission.pending_receipt,&mut admission.mutation);let receipt=admission_effect(receiving,grant,pending,|effect|pages.return_single(slot,effect).map_err(DurableOwnedGroupDecisionError::Retirement))?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));}
                                if !pages.terminal_is_empty(){let pending=&mut admission.pending_receipt;let receipt=admission_effect(receiving,grant,pending,|effect|{let p=pages.close_empty_step(effect).map_err(DurableOwnedGroupDecisionError::Retirement)?;Ok((p!=Default::default()).then_some(p))})?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));}
                                let demand=semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<semio_os_store_one_item_publication::ArtifactMutationPages<DrawingMutation>>>(),depth:1,..Default::default()};
                                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
                                let (pending,slot)=(&mut admission.pending_receipt,&mut admission.pages);let receipt=admission_effect(receiving,grant,pending,|effect|{if effect.remaining_work_units().map_err(DurableOwnedGroupDecisionError::Retirement)?<1||!effect.performed(1).map_err(DurableOwnedGroupDecisionError::Retirement)?{return Ok(None)}*slot=None;Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));
                            }
                            if admission.actor_capture.is_some(){
                                let demand=semio_framework_value::RetirementDemand{copy_bytes:size_of::<semio_framework_value::SharedUtf8>()+size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::SharedUtf8>>>(),depth:1,..Default::default()};
                                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
                                let (pending,actor,capture)=(&mut admission.pending_receipt,&mut admission.actor,&mut admission.actor_capture);let receipt=admission_effect(receiving,grant,pending,|effect|{if effect.remaining_work_units().map_err(DurableOwnedGroupDecisionError::Retirement)?<1||!effect.performed(1).map_err(DurableOwnedGroupDecisionError::Retirement)?{return Ok(None)}*actor=capture.as_mut().unwrap().take_original().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;*capture=None;Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));
                            }
                        }
                        if let Some(admission)=self.value_admission.as_mut(){
                            if admission.intake_refused{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"assembly input retains its original receiving refusal")))}
                            if let Some(progress)=admission.pending_receipt{return Err(DurableOwnedGroupDecisionError::Retirement(semio_framework_value::ValueError::invariant("admission retains an unreturned original receipt").with_retained_progress(progress)))}
                            if let Some(pages)=admission.pages.as_mut(){
                                if !pages.is_empty(){let (pending,slot)=(&mut admission.pending_receipt,&mut admission.mutation);let receipt=admission_effect(receiving,grant,pending,|effect|pages.return_single(slot,effect).map_err(DurableOwnedGroupDecisionError::Retirement))?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));}
                                if !pages.terminal_is_empty(){let pending=&mut admission.pending_receipt;let receipt=admission_effect(receiving,grant,pending,|effect|{let p=pages.close_empty_step(effect).map_err(DurableOwnedGroupDecisionError::Retirement)?;Ok((p!=Default::default()).then_some(p))})?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));}
                                let demand=semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<semio_os_store_one_item_publication::ArtifactMutationPages<ValueMutation>>>(),depth:1,..Default::default()};
                                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
                                let (pending,slot)=(&mut admission.pending_receipt,&mut admission.pages);let receipt=admission_effect(receiving,grant,pending,|effect|{if effect.remaining_work_units().map_err(DurableOwnedGroupDecisionError::Retirement)?<1||!effect.performed(1).map_err(DurableOwnedGroupDecisionError::Retirement)?{return Ok(None)}*slot=None;Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));
                            }
                            if admission.actor_capture.is_some(){
                                let demand=semio_framework_value::RetirementDemand{copy_bytes:size_of::<semio_framework_value::SharedUtf8>()+size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::SharedUtf8>>>(),depth:1,..Default::default()};
                                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked)}
                                let (pending,actor,capture)=(&mut admission.pending_receipt,&mut admission.actor,&mut admission.actor_capture);let receipt=admission_effect(receiving,grant,pending,|effect|{if effect.remaining_work_units().map_err(DurableOwnedGroupDecisionError::Retirement)?<1||!effect.performed(1).map_err(DurableOwnedGroupDecisionError::Retirement)?{return Ok(None)}*actor=capture.as_mut().unwrap().take_original().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;*capture=None;Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?;return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|p|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,p)));
                            }
                        }
drop(self.prepared.take());
                        self.phase = DurableOwnedThreeStoreMapAssemblyPhaseV1::Terminal;
                    } else {
                        self.phase = DurableOwnedThreeStoreMapAssemblyPhaseV1::Binding;
                    }
                }
            }
            DurableOwnedThreeStoreMapAssemblyPhaseV1::Binding => {
                if self.prepared.as_ref().is_some_and(|prepared|!prepared.issuers_captured){return self.advance_issuer_capture(receiving,grant)}
                let prepared=self.prepared.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                if prepared.binding_step==14&&prepared.decision_plan_phase<3 {
                    let owner=match prepared.decision_plan_phase{0=>prepared.parent.selected_previous_authority(),1=>prepared.drawing.selected_previous_authority(),_=>prepared.value.selected_previous_authority()};
                    if let Some(owner)=owner{
                        if !owner.terminal_is_empty()||!self.binding_authority_turn.empty(){
                            let receipt=self.binding_authority_turn.advance(owner,grant.retained_grant(),receiving).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                            return Ok(receipt.map_or(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked,|progress|DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,progress)));
                        }
                    }
                }
                if prepared.binding_step<15 {
                    let result=encoding_turn(receiving,&mut self.binding_turn,|native|prepared.advance_binding(self.parent.as_ref().unwrap(),self.drawing.as_ref().unwrap(),self.value.as_ref().unwrap(),grant,native));
                    return match result {Ok(Some(receipt))=>Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::OwnershipProgress(self.phase,receipt)),Ok(None)=>Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Blocked),Err(error)=>{self.fail(DurableOwnedThreeStoreMapAssemblyFailureV1::Binding(error));Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Progress(self.phase))}};
                }
                return self.advance_mount_birth(receiving,grant);
            }
            DurableOwnedThreeStoreMapAssemblyPhaseV1::Mounted => return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Mounted),
            DurableOwnedThreeStoreMapAssemblyPhaseV1::Terminal => return Ok(DurableOwnedThreeStoreMapAssemblyAdvanceV1::Terminal),
            DurableOwnedThreeStoreMapAssemblyPhaseV1::Empty => return Err(DurableOwnedGroupDecisionError::InvalidOutcome),
        }
        Ok(match self.phase {
            DurableOwnedThreeStoreMapAssemblyPhaseV1::Mounted => DurableOwnedThreeStoreMapAssemblyAdvanceV1::Mounted,
            DurableOwnedThreeStoreMapAssemblyPhaseV1::Terminal => DurableOwnedThreeStoreMapAssemblyAdvanceV1::Terminal,
            phase => DurableOwnedThreeStoreMapAssemblyAdvanceV1::Progress(phase),
        })
    }

    /// 🔬️ What each of the three publications still owns while the assembly sits in a `Closing*`
    /// phase, including the selected original owner that still needs retirement.
    pub fn closing_witness(&self) -> String {
        fn owner<P: Send + Sync + 'static, Mutation: Send + 'static>(publication: &Option<semio_framework_os_store_one_item_batch::lifted_one_item_publication::ArtifactStoreBatchPublication<P, Mutation>>) -> String {
            publication.as_ref().map_or_else(
                || "retired".to_string(),
                |publication| {
                    format!("{:?}/terminal_is_empty={}/admitted={}/staged={}/closing_owner={}/custody={}/work={:?}", publication.phase(), publication.terminal_is_empty(), publication.admitted_items(), publication.staged_items(), publication.closing_owner_witness(),publication.holds_store_custody(),publication.next_close_work(4096))
                },
            )
        }
        format!(
            "phase={:?} failure={} prepared={} host={} parent={} drawing={} value={}",
            self.phase,
            self.failure.is_some(),
            self.prepared.is_some(),
            self.host.is_some(),
            owner(&self.parent_publication),
            owner(&self.drawing_publication),
            owner(&self.value_publication),
        )
    }

    pub fn take_mounted_host(&mut self) -> Option<DurableOwnedMapCommitHostV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>> {
        if self.phase != DurableOwnedThreeStoreMapAssemblyPhaseV1::Mounted || self.mount_birth_demand.is_some() || self.transition_refused {
            return None;
        }
        let host = self.host.take()?;
        self.phase = DurableOwnedThreeStoreMapAssemblyPhaseV1::Empty;
        Some(host)
    }

    /// 📏️ Quotes the exact inline mounted-host handoff into the caller's resident slot.
    pub fn mounted_host_handoff_demand()->semio_framework_value::RetirementDemand{
        semio_framework_value::RetirementDemand{copy_bytes:size_of::<DurableOwnedMapCommitHostV1<ParentP,ParentMutation,DrawingP,DrawingMutation,ValueP,ValueMutation>>()+size_of::<Option<DurableOwnedMapCommitHostV1<ParentP,ParentMutation,DrawingP,DrawingMutation,ValueP,ValueMutation>>>(),depth:1,..Default::default()}
    }

    /// 🧳️ Transfers the original mounted host only into an empty resident slot under paid Work.
    pub fn take_mounted_host_into(
        &mut self,
        output:&mut Option<DurableOwnedMapCommitHostV1<ParentP,ParentMutation,DrawingP,DrawingMutation,ValueP,ValueMutation>>,
        effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,
    )->Result<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError>{
        if output.is_some(){return Err(semio_framework_value::ValueError::invariant("mounted assembly output remains occupied"))}
        if self.phase!=DurableOwnedThreeStoreMapAssemblyPhaseV1::Mounted||self.host.is_none()||self.mount_birth_demand.is_some()||self.transition_refused{return Ok(None)}
        let demand=Self::mounted_host_handoff_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
        *output=Some(self.take_mounted_host().ok_or_else(||semio_framework_value::ValueError::invariant("mounted assembly host changed during funded handoff"))?);
        Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }

    pub fn take_terminal_owners(&mut self) -> Option<DurableOwnedThreeStoreMapAssemblyOwnersV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>> {
        if self.phase != DurableOwnedThreeStoreMapAssemblyPhaseV1::Terminal || self.parent.is_none() || self.drawing.is_none() || self.value.is_none() || self.sink.is_none() || self.failure.is_none() {
            return None;
        }
        let parent_admission=self.parent_admission.take().map(|mut admission|((!admission.actor_handed_off).then(||std::mem::take(&mut admission.actor)),admission.mutation.take()));
        let drawing_admission=self.drawing_admission.take().map(|mut admission|((!admission.actor_handed_off).then(||std::mem::take(&mut admission.actor)),admission.mutation.take()));
        let value_admission=self.value_admission.take().map(|mut admission|((!admission.actor_handed_off).then(||std::mem::take(&mut admission.actor)),admission.mutation.take()));
        let (parent_actor,parent_mutation)=parent_admission.unwrap_or((None,None));
        let (drawing_actor,drawing_mutation)=drawing_admission.unwrap_or((None,None));
        let (value_actor,value_mutation)=value_admission.unwrap_or((None,None));
        let owners = DurableOwnedThreeStoreMapAssemblyOwnersV1 {
            parent: self.parent.take()?,
            drawing: self.drawing.take()?,
            value: self.value.take()?,
            sink: self.sink.take()?,
            parent_actor,drawing_actor,value_actor,
            parent_mutation,drawing_mutation,value_mutation,
            failure: self.failure.take()?,
        };
        self.phase = DurableOwnedThreeStoreMapAssemblyPhaseV1::Empty;
        Some(owners)
    }

    /// 📏️ Quotes the transfer of one original unadmitted actor into a resident destination.
    pub fn terminal_actor_handoff_demand()->semio_framework_value::RetirementDemand{
        semio_framework_value::RetirementDemand{copy_bytes:size_of::<semio_framework_value::SharedUtf8>()+size_of::<Option<semio_framework_value::SharedUtf8>>()+size_of::<bool>(),depth:1,..Default::default()}
    }

    /// 🎭️ Transfers only the selected original actor before the remaining terminal owners.
    pub fn take_terminal_actor_into(&mut self,role:&str,output:&mut Option<semio_framework_value::SharedUtf8>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError>{
        if self.phase!=DurableOwnedThreeStoreMapAssemblyPhaseV1::Terminal{return Ok(None)}
        match role{PARENT_ROLE=>match self.parent_admission.as_mut(){Some(owner)=>take_input_actor(owner,output,effect),None=>Ok(None)},DRAWING_ROLE=>match self.drawing_admission.as_mut(){Some(owner)=>take_input_actor(owner,output,effect),None=>Ok(None)},VALUE_ROLE=>match self.value_admission.as_mut(){Some(owner)=>take_input_actor(owner,output,effect),None=>Ok(None)},_=>Err(semio_framework_value::ValueError::invariant("unknown terminal actor role"))}
    }

    /// 📏️ Quotes the exact terminal owner handoff into the caller's resident slot.
    pub fn terminal_owners_handoff_demand()->semio_framework_value::RetirementDemand{
        semio_framework_value::RetirementDemand{copy_bytes:size_of::<DurableOwnedThreeStoreMapAssemblyOwnersV1<ParentP,ParentMutation,DrawingP,DrawingMutation,ValueP,ValueMutation>>()+size_of::<Option<DurableOwnedThreeStoreMapAssemblyOwnersV1<ParentP,ParentMutation,DrawingP,DrawingMutation,ValueP,ValueMutation>>>(),depth:1,..Default::default()}
    }

    /// 🧳️ Transfers terminal owners only into an empty resident slot under the original paid effect.
    pub fn take_terminal_owners_into(
        &mut self,
        output:&mut Option<DurableOwnedThreeStoreMapAssemblyOwnersV1<ParentP,ParentMutation,DrawingP,DrawingMutation,ValueP,ValueMutation>>,
        effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,
    )->Result<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError>{
        if output.is_some(){return Err(semio_framework_value::ValueError::invariant("terminal assembly output remains occupied"))}
        if self.phase!=DurableOwnedThreeStoreMapAssemblyPhaseV1::Terminal||self.parent.is_none()||self.drawing.is_none()||self.value.is_none()||self.sink.is_none()||self.failure.is_none(){return Ok(None)}
        let demand=Self::terminal_owners_handoff_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
        *output=Some(self.take_terminal_owners().ok_or_else(||semio_framework_value::ValueError::invariant("terminal assembly owners changed during funded handoff"))?);
        Ok(Some(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.phase == DurableOwnedThreeStoreMapAssemblyPhaseV1::Empty
            && self.parent.is_none()
            && self.drawing.is_none()
            && self.value.is_none()
            && self.parent_admission.is_none()
            && self.drawing_admission.is_none()
            && self.value_admission.is_none()
            && self.parent_factory.is_none()
            && self.drawing_factory.is_none()
            && self.value_factory.is_none()
            && self.parent_publication.is_none()
            && self.drawing_publication.is_none()
            && self.value_publication.is_none()
            && self.parent_prepared.is_none()
            && self.drawing_prepared.is_none()
            && self.value_prepared.is_none()
            && self.prepared.is_none()
            && self.host.is_none()
            && self.sink.is_none()
            && self.failure.is_none()
            && self.transition_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty
            && self.transition_failure.is_none() && !self.transition_refused && !self.prepared_birth_started && !self.issuer_capture_started && self.mount_birth_demand.is_none() && !self.mount_birth_cancelled && self.binding_turn.empty() && self.binding_authority_turn.empty() && self.binding_retirement_member==0
    }
}

impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> Drop for DurableOwnedThreeStoreMapAssemblyV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: DurableStoreSnapshot,
    ParentMutation: DurableStoreMutation<ParentP>,
    DrawingP: DurableStoreSnapshot,
    DrawingMutation: DurableStoreMutation<DrawingP>,
    ValueP: DurableStoreSnapshot,
    ValueMutation: DurableStoreMutation<ValueP>,
{
    fn drop(&mut self) {
        assert!(
            std::thread::panicking()
                || self.phase == DurableOwnedThreeStoreMapAssemblyPhaseV1::Empty
                && self.parent.is_none()
                && self.drawing.is_none()
                && self.value.is_none()
                && self.parent_admission.is_none()
                && self.drawing_admission.is_none()
                && self.value_admission.is_none()
                && self.parent_publication.is_none()
                && self.drawing_publication.is_none()
                && self.value_publication.is_none()
                && self.prepared.is_none()
                && self.host.is_none()
                && self.sink.is_none()
                && self.transition_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty
                && self.transition_failure.is_none() && !self.transition_refused && !self.prepared_birth_started && !self.issuer_capture_started && self.mount_birth_demand.is_none() && !self.mount_birth_cancelled && self.binding_turn.empty() && self.binding_authority_turn.empty() && self.binding_retirement_member==0,
            "durable fixed-three Map assembly reached Drop before mounted or terminal owner handoff"
        );
    }
}

impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> DurableOwnedThreeStoreBoundV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation> {
    pub fn begin_retained_commit(mut self) -> Result<DurableOwnedThreeStoreCommitV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>, (DurableOwnedGroupDecisionError, Self)> {
        if self.decision_pack.is_none() {
            return Err((DurableOwnedGroupDecisionError::InvalidOutcome,self));
        }
        let decision_pack = self.decision_pack.take().expect("decision admission retains its exact pack");
        let decision_sha256 = self.decision.decision_sha256.clone();
        let visibility_owner = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
        let visibility = visibility_owner.view();
        Ok(DurableOwnedThreeStoreCommitV1 {
            parent: Some(self.parent),
            drawing: Some(self.drawing),
            value: Some(self.value),
            decision: Some(self.decision),
                        decision_retirement:None,output_retirement:None,journal_birth_effect:Default::default(),journal_birth_demand:None,journal_birth_work:None,journal_birth_failure:None,journal_birth_refused:false,lease_publication_settling:false,receipt_handoff:None,journal_receipt_started:false,journal_commit_started:false,journal_commit_settling:false,invalid_receipt_retirement:None,journal_receipt_invalid:false,invalid_receipt_turn_started:false,journal_absence_started:false,abort_transition_settling:false,abort_transition_started:false,
decision_pack: Some(decision_pack),
            decision_sha256,
            visibility_owner: Some(visibility_owner),
            visibility: Some(visibility),
            journal: None,
            receipt: None,
            phase: DurableOwnedThreeStoreCommitPhaseV1::StagingParent,
            recovery_committed: false,
            cancel_requested: false,
            cancel_forwarded: false,
            journal_close_started: false,
        })
    }

    pub(super) fn begin_retained_recovery(self, receipt: DurableOwnedGroupJournalReceiptV1) -> Result<DurableOwnedThreeStoreCommitV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>, DurableOwnedGroupDecisionError> {
        self.decision.validate()?;
        if receipt.decision_sha256 != self.decision.decision_sha256 || receipt.anchor_sha256 != self.decision.anchor_sha256 || receipt.transaction_id == 0 {
            return Err(DurableOwnedGroupDecisionError::InvalidHash);
        }
        let decision_sha256 = self.decision.decision_sha256.clone();
        let visibility_owner = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
        let visibility = visibility_owner.view();
        Ok(DurableOwnedThreeStoreCommitV1 {
            parent: Some(self.parent),
            drawing: Some(self.drawing),
            value: Some(self.value),
            decision: Some(self.decision),
                        decision_retirement:None,output_retirement:None,journal_birth_effect:Default::default(),journal_birth_demand:None,journal_birth_work:None,journal_birth_failure:None,journal_birth_refused:false,lease_publication_settling:false,receipt_handoff:None,journal_receipt_started:false,journal_commit_started:false,journal_commit_settling:false,invalid_receipt_retirement:None,journal_receipt_invalid:false,invalid_receipt_turn_started:false,journal_absence_started:false,abort_transition_settling:false,abort_transition_started:false,
decision_pack: None,
            decision_sha256,
            visibility_owner: Some(visibility_owner),
            visibility: Some(visibility),
            journal: None,
            receipt: Some(receipt),
            phase: DurableOwnedThreeStoreCommitPhaseV1::StagingParent,
            recovery_committed: true,
            cancel_requested: false,
            cancel_forwarded: false,
            journal_close_started: false,
        })
    }
}
