//! 🔒️ Close terminal of the mounted artifact instance: the conjunction that says every owned store, disposer, lease, reservation and ladder of the instance has drained.

use crate::{LifecycleCtx, LifecycleRef};
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_instance_extension::InstanceExtension;
use store::{MemberFactory, ReferenceSpaceMember};

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> LifecycleRef<'_, A, M, X> {
    /// 🔓️ True when this decoder's only remaining source claim is the command lease, held with nothing pending or merely awaited.
    pub fn command_lease_release_ready(&self,cx:&semio_framework_job::StepContext<'_>)->bool{
        let routing=self.host_event_routing_ref();let owns=routing.owns_original_command_scope(cx);
        (owns&&!self.shared_command_source_pending()||!owns&&routing.awaits_original_command_scope(cx))
            &&!semio_plugin_instance_reserved::ReservedPreparation::<A>::owns_birth(&self.pending.reserved_preparation,&self.pending.reserved_birth,cx)&&!self.owns_original_reserved_mount(cx)&&!self.owns_original_reserved_permit(cx)&&!routing.owns_original_host_event_source(cx)
    }

    pub fn original_typed_tag_pending(&self)->bool{self.original_typed_tag.is_some()||!self.original_typed_tag_close.is_empty()}

    pub fn original_typed_tag_close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        if !self.original_typed_tag_close.is_empty(){self.original_typed_tag_close.demands(body)}else{self.original_typed_tag_close.next_owner_demands::<semio_plugin_tool_machine::ToolTag>(true,&None,body)}
    }

    pub fn close_terminal_is_empty(&self) -> bool {
        self.constructor.constructor_terminal_is_empty()
            && self.close.close_started
            && self.history.pending_command_prune.is_none()
            && !self.history.command_prune_requested()
            && self.history.command_log.pruned_terminal_is_empty()
            && X::terminal_is_empty(&self.time_travel, &self.tool_runs)
            && self.stores.store.close_owned_store_terminal_is_empty()
            && self.stores.config_store.close_owned_store_terminal_is_empty()
            && self.stores.draft_store.close_owned_store_terminal_is_empty()
            && self.stores.interaction_store.close_owned_store_terminal_is_empty()
            && self.close.close_presence_disposer.is_none()
            && self.close.close_transient_disposer.is_none()
            && self.stores.window_config_store.terminal_is_empty()
            && self.stores.window_transient_store.terminal_is_empty()
            && self.stores.retired_window_transient_stores.is_empty()
            && self.stores.retired_window_transient_stores.empty_backing_byte_demand()==Some(0)
            && self.close.close_interaction_disposer.is_none()
            && self.tools.tool_cancellations.terminal_is_empty()
            && self.pending.pending_document_window_admission.is_none()
            && self.tools.pending_tool_lease_admission.is_none()
            && self.media.pending_reserved_producer_permit.is_none()
            && self.media.reserved_mount.is_none()
            && self.media.original_picker.is_none()
            && self.media.natural_source.is_none()
            && self.media.reserved_receipt.is_none()
            && self.media.reserved_mount_construction.terminal_is_empty()
            && self.tools.tool_operations.is_empty()
            && self.tools.detached_retirement_receipt.is_none()
            && self.original_typing.terminal_is_empty()
            && !self.original_emission.pending()
            && self.host_events.routes.terminal_is_empty()
            && self.host_events.action_delivery.terminal_is_empty()
            && !self.original_host_event_command.pending()
            && !self.original_typed_command.pending()
            && self.original_command_scope.is_idle()
            && self.original_typed_tag.is_none()
            && self.original_typed_tag_close.is_empty()
            && self.tools.original_emission_admission.is_none()
            && self.tools.original_emission_receipt.is_none()
            && self.tools.original_emission_result.is_none()
            && self.child_composition.private_child_groups_terminal_is_empty()
            && self.tools.latest_wins_commands.is_empty()
            && self.tools.typed_operation_reservations.iter().all(Option::is_none)
            && self.tools.latest_wins_order.len() == 0
            && self.tools.latest_wins_keys.terminal_is_empty()
            && self.close.close_instance_operation_owner_drained
            && self.tools.instance_operation_owner.close_terminal_is_empty().unwrap_or(false)
            && self.pending.render_failure_terminal_is_empty()
            && self.tools.agent_lane_preview.is_none()
            && self.media.media_submission_refusal_terminal_is_empty()
            && self.ingress.action_ingress_sources_closed()
            && self.media.media_exports.is_empty()
            && self.pending.pending_reserved.is_empty()
            && self.pending.reserved_commits.is_empty()
            && self.pending.reserved_commit_outcome.is_none()
            && self.media.media_closures.is_empty()
            && self.media.snapshot_retirements.is_empty()
            && self.media.segmented_downloads.is_empty()
            && self.media.segmented_closures.is_empty()
            && self.child_composition.child_content_retirements.is_empty()
            && self.child_composition.child_content_retirements.empty_backing_byte_demand()==Some(0)
            && self.close.close_child_member.is_none()
            && self.child_composition.child_member_retirements.is_empty()
            && self.child_composition.child_member_retirements.empty_backing_byte_demand()==Some(0)
            && self.child_composition.children.is_empty()
            && self.roster.peer_roster_publications.is_empty()
            && self.roster.peer_roster_outcomes.is_empty()
            && self.roster.peer_presence.is_none()
            && self.roster.peer_presence_close.is_none()
            && self.roster.peer_presence_retirements.is_empty()
            && self.roster.presence_peer_retirements.is_empty()
            && self.ingest.envelope_ingress.is_empty()
            && self.ingest.envelope_decode_jobs.is_empty()
            && self.ingest.store_replacement_jobs.is_empty()
            && self.ingest.replay_ingress_terminal_is_empty()
            && self.ingest.document_archive_loads.is_empty()
            && self.ingest.document_archive_loads.empty_backing_byte_demand()==Some(0)
            && self.ingest.envelope_field_decoder_retirements.is_empty()
            && self.ingest.envelope_completed_record_retirements.is_empty()
            && self.ladder_ref().retained_fields_terminal_is_empty()
            && self.ladder_ref().mounted_final_backings_are_empty()
            && self.member_read_slot_terminal
            && self.original_controller_close.as_ref().is_none_or(|owner|(owner.terminal)(&self.app))
    }

    pub fn close_blockers_debug(&self) -> String {
        let mut o=String::new();
        macro_rules! b{($($c:expr),*)=>{$(if !($c){o.push_str(stringify!($c));o.push('\n');})*}}
        b!(
            self.constructor.constructor_terminal_is_empty(),
            self.close.close_started,
            self.history.pending_command_prune.is_none(),
            !self.history.command_prune_requested(),
            self.history.command_log.pruned_terminal_is_empty(),
            X::terminal_is_empty(&self.time_travel, &self.tool_runs),
            self.stores.store.close_owned_store_terminal_is_empty(),
            self.stores.config_store.close_owned_store_terminal_is_empty(),
            self.stores.draft_store.close_owned_store_terminal_is_empty(),
            self.stores.interaction_store.close_owned_store_terminal_is_empty(),
            self.close.close_presence_disposer.is_none(),
            self.close.close_transient_disposer.is_none(),
            self.stores.window_config_store.terminal_is_empty(),
            self.stores.window_transient_store.terminal_is_empty(),
            self.stores.retired_window_transient_stores.is_empty(),
            self.stores.retired_window_transient_stores.empty_backing_byte_demand()==Some(0),
            self.close.close_interaction_disposer.is_none(),
            self.tools.tool_cancellations.terminal_is_empty(),
            self.pending.pending_document_window_admission.is_none(),
            self.tools.pending_tool_lease_admission.is_none(),
            self.media.pending_reserved_producer_permit.is_none(),
            self.media.reserved_mount.is_none(),
            self.media.original_picker.is_none(),
            self.media.natural_source.is_none(),
            self.media.reserved_receipt.is_none(),
            self.media.reserved_mount_construction.terminal_is_empty(),
            self.tools.tool_operations.is_empty(),
            self.tools.detached_retirement_receipt.is_none(),
            self.original_typing.terminal_is_empty(),
            !self.original_emission.pending(),
            self.host_events.routes.terminal_is_empty(),
            self.host_events.action_delivery.terminal_is_empty(),
            !self.original_host_event_command.pending(),
            !self.original_typed_command.pending(),
            self.original_command_scope.is_idle(),
            self.original_typed_tag.is_none(),
            self.original_typed_tag_close.is_empty(),
            self.tools.original_emission_admission.is_none(),
            self.tools.original_emission_receipt.is_none(),
            self.tools.original_emission_result.is_none(),
            self.child_composition.private_child_groups_terminal_is_empty(),
            self.tools.latest_wins_commands.is_empty(),
            self.tools.typed_operation_reservations.iter().all(Option::is_none),
            self.tools.latest_wins_order.len() == 0,
            self.tools.latest_wins_keys.terminal_is_empty(),
            self.close.close_instance_operation_owner_drained,
            self.tools.instance_operation_owner.close_terminal_is_empty().unwrap_or(false),
            self.pending.render_failure_terminal_is_empty(),
            self.tools.agent_lane_preview.is_none(),
            self.media.media_submission_refusal_terminal_is_empty(),
            self.ingress.action_ingress_sources_closed(),
            self.media.media_exports.is_empty(),
            self.pending.pending_reserved.is_empty(),
            self.pending.reserved_commits.is_empty(),
            self.pending.reserved_commit_outcome.is_none(),
            self.media.media_closures.is_empty(),
            self.media.snapshot_retirements.is_empty(),
            self.media.segmented_downloads.is_empty(),
            self.media.segmented_closures.is_empty(),
            self.child_composition.child_content_retirements.is_empty(),
            self.child_composition.child_content_retirements.empty_backing_byte_demand()==Some(0),
            self.close.close_child_member.is_none(),
            self.child_composition.child_member_retirements.is_empty(),
            self.child_composition.child_member_retirements.empty_backing_byte_demand()==Some(0),
            self.child_composition.children.is_empty(),
            self.roster.peer_roster_publications.is_empty(),
            self.roster.peer_roster_outcomes.is_empty(),
            self.roster.peer_presence.is_none(),
            self.roster.peer_presence_close.is_none(),
            self.roster.peer_presence_retirements.is_empty(),
            self.roster.presence_peer_retirements.is_empty(),
            self.ingest.envelope_ingress.is_empty(),
            self.ingest.envelope_decode_jobs.is_empty(),
            self.ingest.store_replacement_jobs.is_empty(),
            self.ingest.replay_ingress_terminal_is_empty(),
            self.ingest.document_archive_loads.is_empty(),
            self.ingest.document_archive_loads.empty_backing_byte_demand()==Some(0),
            self.ingest.envelope_field_decoder_retirements.is_empty(),
            self.ingest.envelope_completed_record_retirements.is_empty(),
            self.ladder_ref().retained_fields_terminal_is_empty(),
            self.ladder_ref().mounted_final_backings_are_empty(),
            self.member_read_slot_terminal,
            self.original_controller_close.as_ref().is_none_or(|owner|(owner.terminal)(&self.app))
        );
        if let Some(backing)=self.ladder_ref().first_occupied_mounted_backing(){
            o.push_str(backing);
            o.push('\n');
        }
        o
    }
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> LifecycleCtx<'_, A, M, X> {
    /// 🔓️ A refused command keeps its lease while the original caller still has a source to retire.
    pub fn settle_command_lease<T>(&mut self, result: &Result<Option<T>, semio_framework_job::OriginalTurnFailure>, cx: &semio_framework_job::StepContext<'_>) {
        if matches!(result, Ok(Some(_))) || result.is_err() && self.shared().command_lease_release_ready(cx) {
            self.original_command_scope.release(cx);
        }
    }

    pub fn close_original_typed_tag(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_value::RetainedCloneStep,semio_framework_job::OriginalTurnFailure>{
        if !self.original_typed_command.original_binding()?.matches(cx)||Some(self.original_typed_command.original_decoder()?)!=cx.native_receiving_identity(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"direct tool tag requires its original command receiving source").into())}
        let body=self.original_typed_command.original_body()?;let d=self.shared().original_typed_tag_close_demands(body)?;let mut output=semio_framework_value::RetainedCloneStep::Progress(Default::default());
        semio_framework_job::close_original_effect_step(cx,d,|effect|{let poll=if !self.original_typed_tag_close.is_empty(){self.original_typed_tag_close.step_granted(body,effect)}else{semio_plugin_job::original_steps::begin(&mut *self.original_typed_tag_close,&mut **self.original_typed_tag,effect)};if let semio_framework_value::RetainedWorkPoll::Complete(turn)=&poll{if let Ok(step)=&turn.result{output=step.clone()}}poll})?;Ok(output)
    }

}
