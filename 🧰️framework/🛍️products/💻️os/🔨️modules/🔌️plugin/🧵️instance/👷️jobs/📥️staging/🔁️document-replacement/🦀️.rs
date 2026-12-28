//! 🫏️ Staged slice of the `document-replacement` band of the mounted artifact instance: its `instance-jobs` members (WP6 step S0 of the instance family).
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_plugin_instance_history::history_components::CommandHistory;
use semio_plugin_decl_emission::Emit;
use semio_framework::FaultFrom;
use std::future::Future;
use semio_plugin_instance_stores::stores_components::InstanceStores;
use std::mem::ManuallyDrop;
use protocol::OpText;
use crate::jobs_components::{PendingReserved, ToolOperations};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::{RetirementDemand, ValueError};
use semio_plugin_window_transient::window_transient::WindowTransientOwnerRegistry;
use semio_ui_contract::*;

/// 🪪️ A persistent original loan owns one window renewal admission until its atomic publication and paid return.
#[doc(hidden)]
pub struct DocumentWindowResetAdmission{pub source:std::mem::ManuallyDrop<Option<semio_framework_job::OriginalCallerSourceLoan>>,pub generation:Option<u64>,pub committed:bool,pub returning:bool}

impl DocumentWindowResetAdmission{
 pub fn validate(&self,scope_generation:u64,cx:&semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{if !self.returning{self.source.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original window renewal loan is absent"))?.validate_context(cx)?;}if self.generation.is_some_and(|generation|generation!=scope_generation){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original ready window renewal changed its exact generation").into())}Ok(())}
}

/// 🔁️ Shared document replacement invalidates concrete window transients and retains displaced owners.
impl<A: ArtifactApp> PendingReserved<A> {
    pub fn commit_document_window_reset(&mut self, stores: &mut InstanceStores<A>, history: &mut CommandHistory<A>,replacement:&mut Option<WindowTransientOwnerRegistry>,scope_generation:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        let admission=self.pending_document_window_admission.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"window publication has no original renewal admission"))?;admission.validate(scope_generation,cx)?;if admission.generation.is_none()||admission.committed{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"window publication requires one ready unused original renewal" ).into())}
        self.install_document_window_reset(stores,history,replacement)?;
        self.pending_document_window_admission.as_mut().unwrap().committed=true;
        Ok(())
    }

    /// 🪟️ Installs prepared windows while the mounted document replacement holds its publication permit.
    pub fn install_document_window_reset(&mut self,stores:&mut InstanceStores<A>,history:&mut CommandHistory<A>,replacement:&mut Option<WindowTransientOwnerRegistry>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        let replacement=replacement.take().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"document reset lost its retained replacement"))?;
        let generation=replacement.document_generation();
        let displaced=std::mem::replace(&mut stores.window_transient_store,replacement);
        if !displaced.terminal_is_empty(){stores.retired_window_transient_stores.insert_admitted(generation,displaced);}
        history.invalidate_cache();
        Ok(())
    }


    pub fn document_window_admission_demands(&self)->semio_framework_value::RetirementDemand{self.pending_document_window_admission.as_ref().map_or(Default::default(),|admission|admission.source.as_ref().map_or(semio_framework_value::RetirementDemand{depth:1,..Default::default()},semio_framework_job::OriginalCallerSourceLoan::retirement_demands))}

    pub fn close_document_window_admission(&mut self,cx:&mut semio_framework_job::StepContext<'_>,closing:bool)->Result<semio_plugin_ownership::bounded_ownership::PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
        let Some(admission)=self.pending_document_window_admission.as_mut()else{return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Complete(Default::default()))};if !closing&&!admission.committed{return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::AwaitingInput{reason:"original window renewal awaits its candidate publication"})}
        if let Some(source)=admission.source.as_mut(){admission.returning=true;let step=source.close_step(cx.original_source_parent()?,cx)?;if source.terminal_is_empty(){admission.source.take();}return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(step.progress()))}
        let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(Default::default()))}self.pending_document_window_admission.take();cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);Ok(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Complete(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()}))
    }
}

fn displaced_write_candidate(issuer:Option<u64>,id:u64,writes:bool,terminal:bool,committed:bool,handed_off:bool)->bool{Some(id)!=issuer&&writes&&!terminal&&!committed&&!handed_off}

#[cfg(test)]
mod displaced_write_tests{
    use super::displaced_write_candidate;
    #[test]
    fn selects_only_uncommitted_foreign_writers(){
        let rows:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/displaced-writer.json")).unwrap();
        for row in rows.as_array().unwrap(){
            let actual=displaced_write_candidate(row["issuer"].as_u64(),row["id"].as_u64().unwrap(),row["writes"].as_bool().unwrap(),row["terminal"].as_bool().unwrap(),row["committed"].as_bool().unwrap(),row["handedOff"].as_bool().unwrap());
            assert_eq!(actual,row["selected"].as_bool().unwrap(),"{}",row["name"]);
        }
    }
}

/// 🔁️ Shared document replacement invalidates concrete window transients and retains displaced owners.
impl<A: ArtifactApp> ToolOperations<A> {
    pub fn admit_document_window_reset(&mut self, pending: &mut PendingReserved<A>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if pending.pending_document_window_admission.is_none(){let mut source=None;if !cx.original_source_parent()?.admit_loan(&mut source,cx)?{return Ok(false)}*pending.pending_document_window_admission=Some(DocumentWindowResetAdmission{source:std::mem::ManuallyDrop::new(source),generation:None,committed:false,returning:false});return Ok(false)}
        let admission=pending.pending_document_window_admission.as_ref().unwrap();admission.validate(self.tool_cancellations.scope_generation(),cx)?;if admission.committed{return Ok(false)}if admission.generation.is_some(){return Ok(true)}
        if !self.tool_cancellations.ready(){
            self.tool_cancellations.admit_step(cx.original_source_parent()?,cx)?;
            return Ok(false)
        }
        while self.refuse_displaced_queued_write()?{}
        if !self.tool_cancellations.renew_scope_generation(cx)?{self.end_displaced_operations(cx)?;return Ok(false)}pending.pending_document_window_admission.as_mut().unwrap().generation=Some(self.tool_cancellations.scope_generation());Ok(false)
    }

    /// 🗣️ Ends one write that committed nothing with a `document.replaced` fault page, first acknowledging a page it already presented; `issuer` names the operation whose own load this is. Answers whether it acted.
    pub fn refuse_displaced_write(&mut self,issuer:Option<u64>)->Result<bool,semio_framework::Fault>{
        let found=(0..semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS).find_map(|index|self.tool_operations.entry(index).filter(|(id,operation)|displaced_write_candidate(issuer,*id,self.operation_writes(&operation.verb),operation.terminal_fault.is_some()||operation.user_cancel_requested,operation.published_artifact||operation.published_config||operation.published_window_config||operation.owned_child_committed||operation.pending_artifact_publication.as_ref().is_some_and(|pending|pending.accepted_receipt().is_some()||matches!(pending,semio_plugin_composition_publication::PendingArtifactStorePublication::Artifact(publication) if publication.published)),operation.page_publication.effect_handed_off)&&match operation.result_page{None=>matches!(operation.stage,semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Worker|semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Publishing),Some(_)=>operation.result_page_presented&&operation.stage!=semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Retiring}).map(|(id,operation)|(*id,operation.verb.clone(),operation.stage,operation.result_page.as_ref().map(|page|page.token))));
        let Some((id,verb,stage,page))=found else{return Ok(false)};
        if let Some(token)=page{let Some(operation)=self.tool_operations.get_mut(id)else{return Ok(false)};return operation.acknowledge_result_page(token)}
        let refusal=semio_framework::Fault::new(semio_framework::FaultOrigin::Framework,semio_framework::FaultCode::new("document.replaced"),format!("'{verb}' was not applied: the document was replaced"));
        if stage==semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Worker{self.fault_typed_operation_worker(id,&refusal)?;return Ok(true)}
        self.fault_typed_operation_publication_with(id,&refusal)
    }

    /// 🚯️ Refuses one write still queued for its start with a `document.replaced` fault, so a command issued against the replaced document never reaches the next one. Answers whether it acted.
    pub fn refuse_displaced_queued_write(&mut self)->Result<bool,semio_framework::Fault>{
        let found=(0..semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS).find_map(|index|self.latest_wins_commands.entry(index).filter(|(_,pending)|!pending.closing&&pending.admission.as_ref().is_some_and(|admission|self.operation_writes(&admission.verb))).map(|(id,_)|*id));
        let Some(id)=found else{return Ok(false)};
        let Some(pending)=self.latest_wins_commands.get_mut(id) else{return Ok(false)};
        let verb=pending.admission.as_ref().map(|admission|admission.verb.clone()).unwrap_or_default();
        let refusal=semio_framework::Fault::new(semio_framework::FaultOrigin::Framework,semio_framework::FaultCode::new("document.replaced"),format!("'{verb}' was not applied: the document was replaced"));
        *pending.fault=Some(refusal.into());
        pending.quote_refusal();
        pending.closing=true;
        if let Some(lease)=pending.lease.as_ref(){lease.cancel();}
        Ok(true)
    }

    /// ✍️ Whether `verb` writes: every verb but a view or interaction verb.
    fn operation_writes(&self,verb:&str)->bool{!matches!(self.declared_action_kind(verb),Some(semio_framework::ActionKind::View|semio_framework::ActionKind::Interaction))&&!semio_plugin_interaction::interaction_topology::INTERACTION_ACTION_IDS.contains(&verb)}

    /// 🪓️ A replacement never waits for an operation of the document it replaces: while such a lease holds back the scope renewal, it refuses one uncommitted write or else closes one operation per turn, and every write it closes sends its completion witness without waiting for a host acknowledgement.
    pub fn end_displaced_operations(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        if !self.tool_cancellations.renewal_blocker().is_some_and(|blocker|blocker.starts_with("a live tool")){return Ok(())}
        if self.refuse_displaced_write(None)?{return Ok(())}
        let found=(0..semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS).find_map(|index|self.tool_operations.entry(index).filter(|(_,operation)|operation.stage!=semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Retiring&&(operation.result_page.is_none()||operation.result_page_presented||!self.operation_writes(&operation.verb)||operation.published_artifact||operation.published_config||operation.published_window_config)).map(|(id,operation)|(*id,self.operation_writes(&operation.verb)&&!operation.result_page.as_ref().is_some_and(|page|page.lane==semio_plugin_decl_app::tool_contract::TypedOperationResultLane::Terminal))));
        let Some((id,witness))=found else{return Ok(())};
        if witness&&self.typed_completion_outbox.items.len()>=self.typed_completion_outbox.capacity{return Ok(())}
        let Some(operation)=self.tool_operations.get_mut(id)else{return Ok(())};
        operation.close_step(cx)?;
        if witness&&operation.stage==semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Retiring{
            if self.typed_completion_outbox.push(semio_plugin_job::TypedOperationCompletionWitness{operation:id,ui_scope:semio_framework::kernel::UiDirtyScope::Full}).is_err(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"a displaced operation lost its completion witness").into())}
        }
        Ok(())
    }

    /// 🧭️ Names the gate that keeps [`Self::admit_document_window_reset`] from admitting the window renewal, with every live typed operation and the retirement owner it still waits on, so a replacement commit never stalls without a typed reason.
    pub fn document_window_reset_wait(&self,pending:&PendingReserved<A>)->String{
        let gate=match pending.pending_document_window_admission.as_ref(){
            None=>"window renewal loan admission is pending",
            Some(admission)if admission.committed=>"window renewal already committed",
            Some(admission)if admission.generation.is_some()=>"window renewal is admitted",
            Some(_)if !self.tool_cancellations.ready()=>"the cancellation issuer is not ready",
            Some(_)=>self.tool_cancellations.renewal_blocker().unwrap_or("the cancellation scope renewal is paying its swap"),
        };
        let holders=(0..semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS).filter_map(|index|self.tool_operations.entry(index)).map(|(id,operation)|format!("op {id} '{}' {:?} waits on {}",operation.verb,operation.stage,operation.retirement_blocker())).collect::<Vec<_>>().join(", ");
        format!("{gate} [{holders}]")
    }
}
