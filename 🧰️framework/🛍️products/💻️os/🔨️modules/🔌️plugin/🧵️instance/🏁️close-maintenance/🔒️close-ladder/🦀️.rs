//! 🔚️ The close ladder of one hosted app: every owned field the app retains beyond its stores is released through exact per-axis quotes and an unchanged caller grant.
use store::os_store::ArtifactStoreNativeVcsTurn as _;
use semio_plugin_ownership::bounded_ownership::{ARTIFACT_LIVE_OUTPUT_SLOTS, PluginLifecycleStep};
use crate::{LifecycleCtx, LifecycleRef};
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_views::child_view::CHILD_CONTENT_SLOTS;
use semio_plugin_child::ChildMemberRetirement;
use semio_framework::Fault;
use semio_plugin_instance_extension::InstanceExtension;
use store::{MemberFactory, ReferenceSpaceMember};
use semio_plugin_instance_jobs::jobs_components::ToolOperations;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure;
use semio_framework_value::{RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_plugin_instance_jobs::jobs_close_ladder::{handoff, handoff_demand};
use semio_plugin_instance_ladders::ladders_close_ladder::{CloseRung, child_grant, nested, registry_demands, registry_step, peer_roster_registry_demands, peer_roster_registry_step};

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> LifecycleRef<'_, A, M, X> {
    /// 🪜️ Closes the original typed source before retained fields that own its shared declarations.
    fn close_rung_now(&self) -> CloseRung {
        let rung = self.ladder_ref().close_rung();
        if matches!(rung, CloseRung::RetainedFields) && self.original_typed_command.pending() {
            return CloseRung::TypedOperations;
        }
        let emission_pending = self.tools.original_emission_admission.is_some() || self.tools.original_emission_result.is_some() || self.tools.original_emission_receipt.is_some() || self.tools.original_emission_construction.as_ref().is_some_and(|admission| !admission.terminal_is_empty());
        if emission_pending && matches!(rung, CloseRung::ToolLeaseAdmission | CloseRung::DocumentWindowAdmission | CloseRung::CancellationSlots | CloseRung::CancellationIssuer) {
            return CloseRung::TypedOperations;
        }
        if !matches!(rung, CloseRung::FinalBackings | CloseRung::Uncovered) {
            return rung;
        }
        let typed_pending = self.original_host_event_command.pending()
            || !self.host_events.action_delivery.terminal_is_empty()
            || self.original_typed_tag_pending()
            || self.original_typed_command.pending()
            || !self.original_typing.terminal_is_empty()
            || self.original_emission.pending()
            || !self.host_events.routes.terminal_is_empty();
        if typed_pending {
            CloseRung::TypedOperations
        } else {
            rung
        }
    }


    /// 📏️ Quotes the next close turn on every independent axis; a closed app owes nothing.
    pub fn close_ladder_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let fault = |fault: Fault| ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated, fault.message);
        match self.close_rung_now() {
            CloseRung::Begin | CloseRung::PendingReserved | CloseRung::ReservedOutcome | CloseRung::DetachChildRoot | CloseRung::DetachChildren | CloseRung::PeerRosterOutcomes => Ok(handoff_demand()),
            CloseRung::DetachPeerPresence => self.ladder_ref().detach_peer_presence_demands(body),
            CloseRung::ReservedCommit=>{if let Some(commit)=self.pending.reserved_commits.front(){if let semio_plugin_job::reserved_jobs::FrameworkReservedCommitStage::Repin{pins,publication,retirement,resident,closing,..}=&commit.stage{if pins.is_some()||publication.is_some()||!retirement.is_empty()||!resident.terminal_is_empty(){return self.stores.checkpoint_composition_pins_close_demands(pins,publication,retirement,resident,*closing,4096)}}if let semio_plugin_job::reserved_jobs::FrameworkReservedCommitStage::Revert{command:Some(command),resident,..}=&commit.stage{return if command.terminal_is_empty(){if !resident.terminal_is_empty(){return Ok(resident.close_demands(4096))}Ok(RetirementDemand{copy_bytes:size_of::<Option<store::os_store::ArtifactNativeVcsCommand<A::Snapshot,A::Mutation>>>(),depth:1,..Default::default()})}else{self.stores.store.native_vcs_command_close_demands(command,body)}}if !commit.meta.terminal_is_empty(){return commit.meta.close_demands(body)}}Ok(handoff_demand())},
            CloseRung::CancellationSlots => {let mut demand=self.tools.tool_cancellations.cancellation_cleanup_demands(self.close.close_cancellation_cursor,body,false)?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<usize>()).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"original cancellation cursor quote overflow"))?;Ok(demand)},
            CloseRung::DirectIngress => self.stores.window_config_store.direct_ingress_demands(body),
            CloseRung::CommandPrune => self.history.command_prune_demands(true, body),
            CloseRung::GrantedMounted => self.ladder_ref().granted_mounted_retirement_demands(body),
            CloseRung::PrivateChildGroups => self.child_composition.private_child_group_close_demands(body),
            CloseRung::ToolRuns => self.tool_run_ref().tool_run_retirement_demand(body),
            CloseRung::TimeTravel => self.time_travel_ref().time_travel_close_demands(body),
            CloseRung::ToolOverlay => self.render_ref().tool_overlay_close_demand(body),
            CloseRung::LocalQuery => self.interaction.local_interaction_query.as_ref().map_or(Ok(Default::default()), |query| if query.is_closing() && !query.reply_ready() { nested(query.retirement_demands(body)?) } else { Ok(handoff_demand()) }),
            CloseRung::ChildSnapshotReturns => self.child_composition.child_snapshot_read_returns_demands(body),
            CloseRung::SnapshotReturns => self.ingest.snapshot_read_returns_demands(&self.stores, &self.interaction, body),
            CloseRung::PresenceLocalReads => self.stores.presence_store.maintenance_local_reads_demands(body),
            CloseRung::MountedJobs => self.tools.live_runtime_instance_id.map_or(Ok(Default::default()), |instance_id| A::mounted_job_close_demands(instance_id, body)),
            CloseRung::LatestWinsKeys => Ok(RetirementDemand { depth: 1, ..Default::default() }),
            CloseRung::LatestWinsCommands => self.tools.latest_wins_order.items.front().copied().map_or(Ok(Default::default()), |operation_id| self.tools.close_latest_wins_command_demands(operation_id, body)),
            CloseRung::TypedOperations => if self.original_host_event_command.pending(){self.host_event_routing_ref().original_host_event_close_demands(body)}else if !self.host_events.action_delivery.terminal_is_empty(){self.host_events.action_delivery.close_demands(body)}else if self.original_typed_tag_pending(){self.original_typed_tag_close_demands(body)}else if self.original_typed_command.pending(){self.original_typed_command.close_demands()}else if !self.original_typing.terminal_is_empty(){self.original_typing.close_demands()}else if self.original_emission.pending(){self.original_emission.close_demands()}else if !self.host_events.routes.terminal_is_empty(){self.host_events.routes.close_demands(body)}else{self.tools.close_typed_operation_demands(&self.child_composition, &self.stores, body).map_err(fault)},
            CloseRung::InstanceOwner=>if self.close.close_instance_operation_owner_drained{self.tools.instance_operation_owner.inference_retirement_demands(body)}else{self.tools.instance_operation_owner.retirement_demands(body).map(|demand|if demand==Default::default(){handoff_demand()}else{demand})},
            CloseRung::AgentPreview=>self.tools.agent_lane_preview.as_ref().map_or(Ok(Default::default()),|state|state.retirement_demands(body,self.tools.tool_cancellations.handle())),
            CloseRung::ConfigurationFailure=>self.pending.configuration_failure_demands(body),
            CloseRung::RenderFailure=>self.pending.render_failure_demands(body),
            CloseRung::MediaRefusal => self.media.media_submission_refusal_demands(&self.stores,&self.tools, body),
            CloseRung::ActionIngress=>self.ingress.action_ingress_sources_demands(body, true),
            CloseRung::MediaExports => self.tools.close_media_demands(&self.media.media_exports, body),
            CloseRung::MediaClosures => self.tools.close_media_demands(&self.media.media_closures, body),
            CloseRung::Segments => Ok(self.media.close_segment_demands()),
            CloseRung::SegmentClosures => self.media.close_segment_retirement_demands(body),
            CloseRung::SnapshotRetentions => registry_demands(&self.media.snapshot_retirements, self.close.close_snapshot_cursor, body),
            CloseRung::ChildMemberRetirements => {
                let member = self.ladder_ref().child_member_retirement_demands(body)?;
                if self.child_composition.child_content_retirements.is_empty() { Ok(member) } else { Ok(widest_demand(member, self.ladder_ref().child_root_retirement_demands(body)?)) }
            }
            CloseRung::ChildRootRetirements => self.ladder_ref().child_root_retirement_demands(body),
            CloseRung::ClosingChildMember => self.close.close_child_member.as_ref().map_or(Ok(Default::default()), |retirement| retirement.retirement_demands(body)),
            CloseRung::PeerRoster => peer_roster_registry_demands(&self.roster.peer_roster_publications, self.close.close_peer_roster_cursor, body, self.roster.peer_roster_scope.as_ref().ok_or_else(|| ValueError::invariant("peer roster scope is absent"))?),
            CloseRung::PeerPresenceRetirements => registry_demands(&self.roster.peer_presence_retirements, self.close.close_peer_presence_cursor, body),
            CloseRung::PresencePeerRetirements => registry_demands(&self.roster.presence_peer_retirements, self.close.close_presence_peer_cursor, body),
            CloseRung::EnvelopeIngress => self.ladder_ref().envelope_ingress_demands(true, body),
            CloseRung::EnvelopeDecode => self.ladder_ref().envelope_decode_close_demands(body),
            CloseRung::StoreReplacement => self.ladder_ref().store_replacement_demands(true, body),
            CloseRung::DocumentArchive => self.ladder_ref().document_archive_demands(true, body),
            CloseRung::WindowRetirements => self.ladder_ref().document_windows_retirement_demands(body, true),
            CloseRung::OwnedStores => self.ladder_ref().close_owned_stores_demands(body),
            CloseRung::RetainedFields => self.ladder_ref().retained_fields_close_demand(body),
            CloseRung::ToolLeaseAdmission => self.media.original_tool_lease_close_demands(&self.tools, body),
            CloseRung::DocumentWindowAdmission => Ok(self.pending.document_window_admission_demands()),
            CloseRung::CancellationIssuer => self.tools.tool_cancellations.retirement_demands(body),
            CloseRung::FinalBackings => self.ladder_ref().mounted_final_backing_demand(body)?.ok_or_else(||self.uncovered_close_frontier("final-backings")),
            CloseRung::Uncovered => if self.close_terminal_is_empty(){Ok(Default::default())}else{Err(self.uncovered_close_frontier("uncovered"))},
        }
    }

    fn uncovered_close_frontier(&self, rung: &str) -> ValueError {
        let blockers: String = self.close_blockers_debug().chars().take(2048).collect();
        ValueError::new(semio_framework_value::ValueRefusalKind::UnsupportedOwner, format!("plugin close retains an original frontier without its granted owner authority: {rung}; {blockers}"))
    }


    pub fn close_ladder_quoted_retirement_selected(&self) -> bool {
        match self.close_rung_now() {
            CloseRung::LatestWinsCommands => self.tools.latest_wins_order.items.front().is_some_and(|id| self.tools.latest_wins_quoted_retirement_selected(*id)),
            CloseRung::GrantedMounted => self.ladder_ref().granted_mounted_quoted_retirement_selected(),
            CloseRung::MediaRefusal => self.media.quoted_media_refusal_selected(),
            CloseRung::TypedOperations | CloseRung::OwnedStores | CloseRung::RetainedFields => true,
            _ => false,
        }
    }

}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> LifecycleCtx<'_, A, M, X> {
    /// 🗑️ Takes the closing local query's terminal reply and drops the query once it has drained.
    pub fn take_local_interaction_query_reply(&mut self) -> Option<protocol::LocalInteractionQueryReply> {
        let query = self.interaction.local_interaction_query.as_mut()?;
        let reply = query.take_reply();
        if query.terminal_is_empty() {
            self.interaction.local_interaction_query = None;
        }
        reply
    }

    /// 🎟️ Advances exactly one frontier under the caller's unchanged grant; a closed app answers `Complete`.
    pub fn close_ladder_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, PluginLifecycleFailure> {
        let idle=RetainedCloneProgress::default();let child=child_grant(grant);
        if !self.original_command_scope.is_idle()&&!self.shared().shared_command_source_pending(){self.original_command_scope.clear()}
        match self.shared().close_rung_now(){
            CloseRung::Begin=>{drop(self.ingest.poll_snapshot_read.take());self.tools.tool_cancellations.cancel_scope_generation();self.roster.peer_roster_scope().cancel_now();self.interaction.local_interaction_authority.close();if let Some(query)=self.interaction.local_interaction_query.as_mut(){query.begin_close()}self.tool_runs.begin_close();self.tools.latest_wins_keys.begin_close();self.close.close_started=true;self.render_ctx().begin_gesture_retirement();Ok(RetainedCloneStep::Progress(handoff()))}
            CloseRung::DirectIngress=>{
                let Some(((result,work),_))=cx.with_original_effect(grant,|_,effect|{let result=self.stores.window_config_store.close_direct_ingress(effect);(result,effect.performed_work())}).map_err(PluginLifecycleFailure::from)?else{return Ok(RetainedCloneStep::Progress(idle))};
                semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome{result,work}).map_err(PluginLifecycleFailure::from)
            }
            CloseRung::CommandPrune=>self.history.advance_command_prune_step(&mut self.stores, grant, true).map(ToolOperations::<A>::lifecycle_retained).map_err(PluginLifecycleFailure::from),
            CloseRung::GrantedMounted=>self.ladder_ctx().granted_mounted_retirement_step(cx),
            CloseRung::PrivateChildGroups=>Ok(match self.child_composition.close_private_child_group_step(&mut self.stores, cx, grant)?{semio_framework_job::InteractiveJobCloseStep::Pending{progress}|semio_framework_job::InteractiveJobCloseStep::Complete{progress}=>RetainedCloneStep::Progress(progress),semio_framework_job::InteractiveJobCloseStep::Blocked=>RetainedCloneStep::Progress(idle)}),
            CloseRung::PendingReserved=>{if let Some((_,id))=self.pending.pending_reserved.next_id_from(0){if let Some(pending)=self.pending.pending_reserved.remove(id){self.pending.retire_pending_reserved(pending)}}Ok(RetainedCloneStep::Progress(handoff()))}
            CloseRung::ReservedCommit=>{
                if let Some(commit)=self.pending.reserved_commits.front_mut(){if let semio_plugin_job::reserved_jobs::FrameworkReservedCommitStage::Repin{pins,publication,retirement,resident,closing,..}=&mut commit.stage{if pins.is_some()||publication.is_some()||!retirement.is_empty()||!resident.terminal_is_empty(){let before=cx.retained_progress();let complete=self.stores.checkpoint_composition_pins_unit(pins,publication,retirement,resident,closing,false,4096,cx)?;let p=semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?;if !complete||p!=RetainedCloneProgress::default(){return Ok(RetainedCloneStep::Progress(p))}}}}
                if let Some(commit)=self.pending.reserved_commits.front_mut(){if let semio_plugin_job::reserved_jobs::FrameworkReservedCommitStage::Revert{command:Some(command),..}=&mut commit.stage{
                    if !command.terminal_is_empty(){let before=cx.retained_progress();cx.with_original_retirement(|cx|self.stores.store.close_native_vcs_command(command,cx))?;let p=semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?;return Ok(RetainedCloneStep::Progress(p))}
                    if let semio_plugin_job::reserved_jobs::FrameworkReservedCommitStage::Revert{resident,..}=&mut commit.stage{if !resident.terminal_is_empty(){let before=cx.retained_progress();cx.with_original_retirement(|cx|resident.close_step(cx))?;let p=semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?;return Ok(RetainedCloneStep::Progress(p))}}if let semio_plugin_job::reserved_jobs::FrameworkReservedCommitStage::Revert{command,..}=&mut commit.stage{*command=None;}let d=RetirementDemand{copy_bytes:size_of::<Option<store::os_store::ArtifactNativeVcsCommand<A::Snapshot,A::Mutation>>>(),depth:1,..Default::default()};return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
                }}
                if let Some(commit)=self.pending.reserved_commits.front_mut(){let before=cx.retained_progress();if !commit.meta.terminal_is_empty(){commit.meta.close_step(cx)?;return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}let done=commit.permit.lease.retire_step(&self.tools.tool_cancellations,cx)?;if !done{return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}drop(self.pending.reserved_commits.pop_front());return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}Ok(RetainedCloneStep::Progress(handoff()))
            }
            CloseRung::ReservedOutcome=>{drop(self.pending.reserved_commit_outcome.take());Ok(RetainedCloneStep::Progress(handoff()))}
            CloseRung::ToolRuns=>self.tool_run_ctx().tool_run_close_step(cx).map_err(PluginLifecycleFailure::from),
            CloseRung::TimeTravel=>self.time_travel_ctx().time_travel_close_step_context(grant,cx).map_err(PluginLifecycleFailure::from),
            CloseRung::ToolOverlay=>self.render_ctx().tool_overlay_retirement_step(cx,grant,true).map_err(PluginLifecycleFailure::from),
            CloseRung::LocalQuery=>{
                let Some(query)=self.interaction.local_interaction_query.as_mut()else{return Ok(RetainedCloneStep::Progress(idle))};
                if !query.is_closing(){query.begin_close();return Ok(RetainedCloneStep::Progress(handoff()))}
                if query.reply_ready(){
                    if grant.maximum_items==0||grant.maximum_depth==0{return Ok(RetainedCloneStep::Progress(idle))}
                    drop(self.take_local_interaction_query_reply().ok_or_else(||ValueError::invariant("closing local query lost its terminal reply"))?);
                    return Ok(RetainedCloneStep::Progress(handoff()))
                }
                let step=semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,child,|effect|semio_plugin_ownership::bounded_ownership::plugin_settle_poll(query.close_step(effect)))?;
                Ok(RetainedCloneStep::Progress(step.progress()))
            }
            CloseRung::ChildSnapshotReturns=>semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|self.child_composition.advance_child_snapshot_read_return(effect).map(|step|RetainedCloneStep::Progress(step.progress())).map_err(PluginLifecycleFailure::from)),
            CloseRung::SnapshotReturns=>{if let Some(stage)=self.ingest.next_snapshot_read_return_stage(&self.stores, &self.interaction){self.interaction.snapshot_read_return_stage=stage}semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|self.ingest.advance_snapshot_read_returns_one(&mut self.stores,&mut self.interaction,effect).map(|step|RetainedCloneStep::Progress(step.progress())).map_err(PluginLifecycleFailure::from))}
            CloseRung::PresenceLocalReads=>semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|semio_plugin_ownership::bounded_ownership::plugin_settle_poll(self.stores.presence_store.maintenance_local_reads_step(effect))),
            CloseRung::MountedJobs=>{let Some(instance_id)=self.tools.live_runtime_instance_id else{return Ok(RetainedCloneStep::Progress(idle))};A::mounted_job_close_step(instance_id, cx, grant).map(ToolOperations::<A>::lifecycle_retained)}
            CloseRung::CancellationSlots=>{
                let before=cx.retained_progress();let complete=self.tools.tool_cancellations.cleanup_slot(self.close.close_cancellation_cursor,cx,false)?;
                let progress=semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?;
                if complete&&progress==RetainedCloneProgress::default(){
                    let bytes=std::mem::size_of::<usize>();if cx.retirement_should_yield()||cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_copy_bytes<bytes||cx.retained_grant().maximum_depth==0{return Ok(RetainedCloneStep::Progress(idle))}
                    cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);self.close.close_cancellation_cursor+=1;
                }
                Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))
            },
            CloseRung::LatestWinsKeys=>semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|self.tools.latest_wins_keys.advance(effect).map_err(PluginLifecycleFailure::from)),
            CloseRung::LatestWinsCommands=>{let Some(operation_id)=self.tools.latest_wins_order.items.front().copied()else{return Ok(RetainedCloneStep::Progress(idle))};self.tools.close_latest_wins_command_step(operation_id, grant,cx).map(|step|RetainedCloneStep::Progress(step.progress()))}
            CloseRung::TypedOperations=>{if self.original_host_event_command.pending(){Ok(self.host_event_routing_ctx().close_original_host_event_source(cx)?)}else if !self.host_events.action_delivery.terminal_is_empty(){let before=cx.retained_progress();self.host_events.action_delivery.close_step(cx)?;Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}else if self.shared().original_typed_tag_pending(){Ok(self.close_original_typed_tag(cx)?)}else if self.original_typed_command.pending(){let before=cx.retained_progress();self.original_typed_command.close_step(cx)?;Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}else if !self.original_typing.terminal_is_empty(){let before=cx.retained_progress();self.original_typing.close_step(cx)?;Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}else if self.original_emission.pending(){let before=cx.retained_progress();self.original_emission.close_step(cx)?;Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}else if !self.host_events.routes.terminal_is_empty(){let before=cx.retained_progress();self.host_events.routes.close_step(cx)?;Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?))}else{self.ladder_ctx().close_typed_operation_unit(cx).map(ToolOperations::<A>::lifecycle_retained)}},
            CloseRung::InstanceOwner=>{
                if self.close.close_instance_operation_owner_drained{return self.tools.instance_operation_owner.close_inference_step(cx,grant).map(ToolOperations::<A>::lifecycle_retained)}
                let step=self.tools.instance_operation_owner.close_step(cx,grant)?;let mut progress=step.progress().unwrap_or_default();
                if matches!(step,PluginLifecycleStep::Complete(_)){if !self.tools.instance_operation_owner.close_terminal_is_empty()?{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original dynamic owner completed with retained inferred payload").with_retained_progress(progress).into())}self.close.close_instance_operation_owner_drained=true;if progress==Default::default(){progress.copied_items=1}}
                Ok(RetainedCloneStep::Progress(progress))
            }
            CloseRung::AgentPreview=>self.tools.close_agent_lane_preview(cx, grant).map(ToolOperations::<A>::lifecycle_retained),
            CloseRung::ConfigurationFailure=>self.tools.close_configuration_failure(&mut self.pending, cx, grant).map(ToolOperations::<A>::lifecycle_retained),
            CloseRung::RenderFailure=>self.pending.close_render_failure(cx, grant).map(ToolOperations::<A>::lifecycle_retained),
            CloseRung::MediaRefusal=>self.media.close_media_submission_refusal(&mut self.stores,&mut self.tools, cx, grant).map(ToolOperations::<A>::lifecycle_retained),
            CloseRung::ActionIngress=>self.ingress.close_action_ingress_sources(cx, grant, true).map(ToolOperations::<A>::lifecycle_retained),
            CloseRung::MediaExports=>self.media.close_media_step(&mut self.tools, false, cx, grant),
            CloseRung::MediaClosures=>self.media.close_media_step(&mut self.tools, true, cx, grant),
            CloseRung::Segments=>self.media.close_segment_step(grant),
            CloseRung::SegmentClosures=>self.media.close_segment_retirement_step(cx, grant),
            CloseRung::SnapshotRetentions=>registry_step(&mut self.media.snapshot_retirements,&mut self.close.close_snapshot_cursor,cx,grant).map(|(step,_)|ToolOperations::<A>::lifecycle_retained(step)).map_err(PluginLifecycleFailure::from),
            CloseRung::ChildMemberRetirements=>{let progress=semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|self.ladder_ctx().child_member_retirement_step(effect).map(RetainedCloneStep::Progress).map_err(PluginLifecycleFailure::from))?.progress();if progress==idle&&!self.child_composition.child_content_retirements.is_empty(){return Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|self.ladder_ctx().child_root_retirement_step(effect).map(RetainedCloneStep::Progress).map_err(PluginLifecycleFailure::from))?.progress()))}Ok(RetainedCloneStep::Progress(progress))}
            CloseRung::ChildRootRetirements=>Ok(RetainedCloneStep::Progress(semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|self.ladder_ctx().child_root_retirement_step(effect).map(RetainedCloneStep::Progress).map_err(PluginLifecycleFailure::from))?.progress())),
            CloseRung::DetachChildRoot=>self.ladder_ctx().detach_child_root_step().map_err(PluginLifecycleFailure::from),
            CloseRung::ClosingChildMember=>{let Some(retirement)=self.close.close_child_member.as_mut()else{return Ok(RetainedCloneStep::Progress(idle))};let step=semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|retirement.close_step(effect).map_err(PluginLifecycleFailure::from))?;if let RetainedCloneStep::Complete(progress)=step{if !retirement.terminal_is_empty(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"child member retirement reported Complete without its exact terminal-empty witness").with_retained_progress(progress).into())}drop(self.close.close_child_member.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:progress.copied_items.max(1),..progress}))}Ok(step)}
            CloseRung::DetachChildren=>{if self.close.close_child_member_cursor>=CHILD_CONTENT_SLOTS{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"fixed child-member close cursor exhausted before every exact owner was detached").into())}let index=self.close.close_child_member_cursor;self.close.close_child_member_cursor+=1;if let Some(entry)=self.child_composition.children.take_at(index){*self.close.close_child_member=Some(ChildMemberRetirement::new(entry))}Ok(RetainedCloneStep::Progress(handoff()))}
            CloseRung::PeerRoster=>{let(step,_)=peer_roster_registry_step(&mut self.roster.peer_roster_publications,&mut self.close.close_peer_roster_cursor,&mut self.roster.peer_roster_reservations,self.roster.peer_roster_scope.as_ref().ok_or_else(|| ValueError::invariant("peer roster scope is absent"))?,cx,grant)?;Ok(ToolOperations::<A>::lifecycle_retained(step))}
            CloseRung::PeerRosterOutcomes=>{if let Some((index,generation))=self.roster.peer_roster_outcomes.next_id_from(self.close.close_peer_roster_cursor){drop(self.roster.peer_roster_outcomes.remove(generation).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"peer roster outcome changed before exact removal"))?);self.close.close_peer_roster_cursor=(index+1)%ARTIFACT_LIVE_OUTPUT_SLOTS}Ok(RetainedCloneStep::Progress(handoff()))}
            CloseRung::PeerPresenceRetirements=>registry_step(&mut self.roster.peer_presence_retirements,&mut self.close.close_peer_presence_cursor,cx,grant).map(|(step,_)|ToolOperations::<A>::lifecycle_retained(step)).map_err(PluginLifecycleFailure::from),
            CloseRung::PresencePeerRetirements=>registry_step(&mut self.roster.presence_peer_retirements,&mut self.close.close_presence_peer_cursor,cx,grant).map(|(step,_)|ToolOperations::<A>::lifecycle_retained(step)).map_err(PluginLifecycleFailure::from),
            CloseRung::DetachPeerPresence=>self.ladder_ctx().detach_peer_presence_step(cx,grant).map_err(PluginLifecycleFailure::from),
            CloseRung::EnvelopeIngress=>self.ladder_ctx().drive_envelope_ingress(grant,true).map(ToolOperations::<A>::lifecycle_retained).map_err(PluginLifecycleFailure::from),
            CloseRung::EnvelopeDecode=>self.ladder_ctx().envelope_decode_close_step(cx,grant).map(ToolOperations::<A>::lifecycle_retained),
            CloseRung::StoreReplacement=>self.ladder_ctx().drive_store_replacement_jobs(cx,grant,true).map(ToolOperations::<A>::lifecycle_retained).map_err(PluginLifecycleFailure::from),
            CloseRung::DocumentArchive=>self.ladder_ctx().drive_document_archive_load_retirements(cx,grant,true).map(ToolOperations::<A>::lifecycle_retained).map_err(PluginLifecycleFailure::from),
            CloseRung::WindowRetirements=>{let mut ladder=self.ladder_ctx();semio_plugin_ownership::bounded_ownership::plugin_effect_idle(cx,grant,PluginLifecycleStep::Progress(idle),PluginLifecycleFailure::from,|effect|ladder.retire_document_windows_step(effect,true).map_err(PluginLifecycleFailure::from)).map(ToolOperations::<A>::lifecycle_retained)}
            CloseRung::OwnedStores=>{
                if self.close.close_owned_stage == 6 && !self.close.close_owned_advance_ready && !self.stores.window_config_store.terminal_is_empty() {
                    let before = cx.retained_progress();
                    let step = self.stores.window_config_store.close_step_context(grant, cx)?;
                    let progress = step.progress().unwrap_or_default();
                    let unposted = semio_plugin_ownership::bounded_ownership::original_lifecycle_unposted(progress, before, cx.retained_progress())?;
                    cx.consume_retained(unposted)?;
                    cx.consume_fuel(u64::try_from(semio_plugin_instance_ladders::ladders_lifecycle_stores::original_close_work(unposted.copied_items as u128, &progress)).unwrap_or(u64::MAX));
                    return Ok(RetainedCloneStep::Progress(progress));
                }
                let demand=self.shared().ladder_ref().close_owned_stores_demands(grant.maximum_copy_bytes)?;let (mut kept,mut fault)=(None,None);
                let turn = semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                    let result=self.ladder_ctx().close_owned_stores_step(effect);
                    let progress = match &result {
                        Ok(step) => step.progress().unwrap_or_default(),
                        Err(error) => error.retained_progress(),
                    };
                    let work=semio_plugin_instance_ladders::ladders_lifecycle_stores::original_close_work(effect.performed_work(),&progress);
                    let result = match result {
                        Ok(step) => {
                            kept = Some(step);
                            Ok(RetainedCloneStep::Progress(progress))
                        }
                        Err(error) => {
                            fault = Some(error);
                            Err(ValueError::invariant("owned store close fault is retained by its caller").with_retained_progress(progress))
                        }
                    };
                    semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result, work })
                });
                if let Some(error)=fault{return Err(PluginLifecycleFailure::from(semio_framework_job::OriginalTurnFailure::from(error)))}
                let step=turn.map_err(PluginLifecycleFailure::from)?;
                Ok(kept.map_or(RetainedCloneStep::Progress(step.progress()),ToolOperations::<A>::lifecycle_retained))
            }
            CloseRung::RetainedFields=>{
                let demand=self.shared().ladder_ref().retained_fields_close_demand(grant.maximum_copy_bytes)?;let (mut kept,mut fault)=(None,None);
                let turn=semio_framework_job::close_original_effect_step(cx,demand,|effect|{let result=self.ladder_ctx().retained_fields_close_step(effect);let work=effect.performed_work().max(1);semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:match result{Ok(step)=>{let progress=step.progress();kept=Some(step);Ok(RetainedCloneStep::Progress(progress))},Err(error)=>{let progress=error.retained_progress();fault=Some(error);Err(ValueError::invariant("retained field close fault is retained by its caller").with_retained_progress(progress))}},work})});
                if let Some(error)=fault{return Err(PluginLifecycleFailure::from(semio_framework_job::OriginalTurnFailure::from(error)))}
                let step=turn.map_err(PluginLifecycleFailure::from)?;
                Ok(kept.unwrap_or(RetainedCloneStep::Progress(step.progress())))
            }
            CloseRung::ToolLeaseAdmission=>self.media.close_original_tool_lease(&mut self.tools, cx, grant).map_err(Into::into),
            CloseRung::DocumentWindowAdmission=>self.pending.close_document_window_admission(cx, true).map(ToolOperations::<A>::lifecycle_retained),
            CloseRung::CancellationIssuer=>{let parent=cx.original_source_parent()?;let step=self.tools.tool_cancellations.close_step(parent,cx)?;Ok(match step{semio_framework_job::InteractiveJobCloseStep::Pending{progress}=>RetainedCloneStep::Progress(progress),semio_framework_job::InteractiveJobCloseStep::Complete{progress}=>RetainedCloneStep::Complete(progress),semio_framework_job::InteractiveJobCloseStep::Blocked=>RetainedCloneStep::Progress(Default::default())})},
            CloseRung::FinalBackings=>self.ladder_ctx().release_mounted_final_backing(cx,grant)?.ok_or_else(||self.shared().uncovered_close_frontier("final-backings").into()),
            CloseRung::Uncovered=>if self.shared().close_terminal_is_empty(){Ok(RetainedCloneStep::Complete(idle))}else{Err(self.shared().uncovered_close_frontier("uncovered").into())},
        }
    }}

fn widest_demand(left: RetirementDemand, right: RetirementDemand) -> RetirementDemand {
    RetirementDemand { copy_bytes: left.copy_bytes.max(right.copy_bytes), capacity_bytes: left.capacity_bytes.max(right.capacity_bytes), release_bytes: left.release_bytes.max(right.release_bytes), depth: left.depth.max(right.depth) }
}
