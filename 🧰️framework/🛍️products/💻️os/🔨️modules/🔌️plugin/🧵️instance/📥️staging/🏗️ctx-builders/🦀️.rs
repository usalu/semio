//! 🐂️ Builds shared and exclusive use-case bundles with the instance's fixed extension list.
use semio_plugin_decl_emission::ActionMeta;
#[cfg(any(test, feature = "artifact-app-testing"))]
use std::sync::Arc;
use semio_plugin_decl_app::ArtifactApp;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_time_travel::TimeTravelLedger;
use semio_plugin_instance_commands::command_bundle::CommandCtx;
use semio_plugin_instance_dispatch::dispatch_bundle::DispatchCtx;
use semio_framework_value::DslValue;
use semio_framework::kernel::{Effect, InvocationResult};
use semio_plugin_instance_extension::{ExtensionCtx, ExtensionRef};
use semio_framework::Fault;
use crate::{InstanceExtensions, VcsArtifactApp};
use semio_plugin_instance_ladders::ladder_bundle::{LadderCtx, LadderRef};
use semio_plugin_instance_close_maintenance::{LifecycleCtx, LifecycleRef};
use store::{MemberFactory, ReferenceSpaceMember};
use semio_plugin_instance_render::render_bundle::{RenderCtx, RenderRef};
use semio_plugin_instance_members::MembersCtx;
use semio_plugin_time_travel_turns::time_travel_bundle::{TimeTravelCtx, TimeTravelRef};
use semio_plugin_tool_run_turns::tool_run_bundle::{ToolRunCtx, ToolRunRef};
use semio_plugin_instance_typed_ops::typed_bundle::TypedCtx;
use std::marker::PhantomData;
use semio_plugin_time_travel::TimeTravelActionOutcome;
use semio_plugin_tool_run::ToolRunActionOutcome;

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> VcsArtifactApp<A, M> {
    #[doc(hidden)]
    pub fn render_ctx(&mut self) -> RenderCtx<'_, A, M, InstanceExtensions> {
        RenderCtx { app: &mut self.app, mounted_policy: self.mounted_policy, stores: &mut self.stores, roster: &mut self.roster, interaction: &mut self.interaction, history: &mut self.history, child_composition: &mut self.child_composition, pending: &mut self.pending, tools: &mut self.tools, ingest: &mut self.ingest, tool_runs: &mut self.tool_runs, time_travel: &mut self.time_travel, tool_machines: &mut self.tool_machines, extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn render_ref(&self) -> RenderRef<'_, A, M, InstanceExtensions> {
        RenderRef { app: &self.app, stores: &self.stores, history: &self.history, child_composition: &self.child_composition, tools: &self.tools, ingest: &self.ingest, time_travel: &self.time_travel, tool_machines: &self.tool_machines, extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn dispatch_ctx(&mut self) -> DispatchCtx<'_, A, M, InstanceExtensions> {
        DispatchCtx { app: &mut self.app, mounted_policy: self.mounted_policy, stores: &mut self.stores, roster: &mut self.roster, interaction: &mut self.interaction, history: &mut self.history, host_events: &mut self.host_events, txn: &mut self.txn, child_composition: &mut self.child_composition, pending: &mut self.pending, tools: &mut self.tools, media: &mut self.media, ingest: &mut self.ingest, tool_runs: &mut self.tool_runs, time_travel: &mut self.time_travel, tool_machines: &mut self.tool_machines, extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn typed_ctx(&mut self) -> TypedCtx<'_, A, M, InstanceExtensions> {
        TypedCtx { app: &mut self.app, mounted_policy: self.mounted_policy, stores: &mut self.stores, roster: &mut self.roster, interaction: &mut self.interaction, history: &mut self.history, host_events: &mut self.host_events, txn: &mut self.txn, child_composition: &mut self.child_composition, pending: &mut self.pending, tools: &mut self.tools, media: &mut self.media, ingest: &mut self.ingest, tool_runs: &mut self.tool_runs, time_travel: &mut self.time_travel, tool_machines: &mut self.tool_machines, extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn time_travel_ctx(&mut self) -> TimeTravelCtx<'_, A, M, InstanceExtensions> {
        TimeTravelCtx { app: &mut self.app, mounted_policy: self.mounted_policy, stores: &mut self.stores, roster: &mut self.roster, interaction: &mut self.interaction, history: &mut self.history, host_events: &mut self.host_events, txn: &mut self.txn, child_composition: &mut self.child_composition, pending: &mut self.pending, tools: &mut self.tools, media: &mut self.media, ingest: &mut self.ingest, tool_runs: &mut self.tool_runs, time_travel: &mut self.time_travel, tool_machines: &mut self.tool_machines, extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn time_travel_ref(&self) -> TimeTravelRef<'_, A, M, InstanceExtensions> {
        TimeTravelRef { stores: &self.stores, txn: &self.txn, child_composition: &self.child_composition, tool_runs: &self.tool_runs, time_travel: &self.time_travel, extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn tool_run_ctx(&mut self) -> ToolRunCtx<'_, A, M, InstanceExtensions> {
        ToolRunCtx { app: &mut self.app, mounted_policy: self.mounted_policy, stores: &mut self.stores, roster: &mut self.roster, interaction: &mut self.interaction, history: &mut self.history, child_composition: &mut self.child_composition, pending: &mut self.pending, tools: &mut self.tools, ingest: &mut self.ingest, tool_runs: &mut self.tool_runs, time_travel: &mut self.time_travel, tool_machines: &mut self.tool_machines, extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn tool_run_ref(&self) -> ToolRunRef<'_, A, M, InstanceExtensions> {
        ToolRunRef { stores: &self.stores, child_composition: &self.child_composition, tool_runs: &self.tool_runs, provisional_revisions: self.tool_machines.provisional_revisions(), extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn command_ctx(&mut self) -> CommandCtx<'_, A, M, InstanceExtensions> {
        CommandCtx { original_typing:&mut self.original_typing, original_typed_tag:&mut self.original_typed_tag, original_typed_command:&mut self.original_typed_command, original_emission:&mut self.original_emission, app: &mut self.app, mounted_policy: self.mounted_policy, stores: &mut self.stores, roster: &mut self.roster, ingress: &mut self.ingress, interaction: &mut self.interaction, history: &mut self.history, host_events: &mut self.host_events, txn: &mut self.txn, child_composition: &mut self.child_composition, pending: &mut self.pending, tools: &mut self.tools, media: &mut self.media, ingest: &mut self.ingest, tool_runs: &mut self.tool_runs, time_travel: &mut self.time_travel, tool_machines: &mut self.tool_machines, extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn ladder_ctx(&mut self) -> LadderCtx<'_, A, M, InstanceExtensions> {
        LadderCtx { app: &mut self.app, mounted_policy: self.mounted_policy, stores: &mut self.stores, roster: &mut self.roster, ingress: &mut self.ingress, interaction: &mut self.interaction, history: &mut self.history, host_events: &mut self.host_events, txn: &mut self.txn, child_composition: &mut self.child_composition, pending: &mut self.pending, tools: &mut self.tools, media: &mut self.media, ingest: &mut self.ingest, maintenance: &mut self.maintenance, close: &mut self.close, tool_runs: &mut self.tool_runs, time_travel: &mut self.time_travel, tool_machines: &mut self.tool_machines, extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn ladder_ref(&self) -> LadderRef<'_, A, M, InstanceExtensions> {
        LadderRef { app: &self.app, stores: &self.stores, roster: &self.roster, ingress: &self.ingress, interaction: &self.interaction, history: &self.history, txn: &self.txn, child_composition: &self.child_composition, pending: &self.pending, tools: &self.tools, media: &self.media, ingest: &self.ingest, maintenance: &self.maintenance, close: &self.close, tool_runs: &self.tool_runs, time_travel: &self.time_travel, tool_machines: &self.tool_machines, extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn lifecycle_ctx(&mut self) -> LifecycleCtx<'_, A, M, InstanceExtensions> {
        LifecycleCtx { app: &mut self.app, mounted_policy: self.mounted_policy, original_controller_close: &mut self.original_controller_close, member_read_slot_terminal: self.member_read_slot.terminal_is_empty(), constructor: &mut self.constructor, stores: &mut self.stores, roster: &mut self.roster, ingress: &mut self.ingress, original_typing: &mut self.original_typing, original_emission: &mut self.original_emission, original_typed_command: &mut self.original_typed_command, original_host_event_command: &mut self.original_host_event_command, original_command_scope: &mut self.original_command_scope, original_host_event_scope: &mut self.original_host_event_scope, original_typed_tag: &mut self.original_typed_tag, original_typed_tag_close: &mut self.original_typed_tag_close, interaction: &mut self.interaction, history: &mut self.history, host_events: &mut self.host_events, txn: &mut self.txn, child_composition: &mut self.child_composition, pending: &mut self.pending, tools: &mut self.tools, media: &mut self.media, ingest: &mut self.ingest, maintenance: &mut self.maintenance, close: &mut self.close, tool_runs: &mut self.tool_runs, time_travel: &mut self.time_travel, tool_machines: &mut self.tool_machines, extension: PhantomData }
    }

    #[doc(hidden)]
    pub fn lifecycle_ref(&self) -> LifecycleRef<'_, A, M, InstanceExtensions> {
        LifecycleRef { app: &self.app, original_controller_close: &self.original_controller_close, member_read_slot_terminal: self.member_read_slot.terminal_is_empty(), constructor: &self.constructor, stores: &self.stores, roster: &self.roster, ingress: &self.ingress, original_typing: &self.original_typing, original_emission: &self.original_emission, original_typed_command: &self.original_typed_command, original_host_event_command: &self.original_host_event_command, original_command_scope: &self.original_command_scope, original_host_event_scope: &self.original_host_event_scope, original_typed_tag: &self.original_typed_tag, original_typed_tag_close: &self.original_typed_tag_close, interaction: &self.interaction, history: &self.history, host_events: &self.host_events, txn: &self.txn, child_composition: &self.child_composition, pending: &self.pending, tools: &self.tools, media: &self.media, ingest: &self.ingest, maintenance: &self.maintenance, close: &self.close, tool_runs: &self.tool_runs, time_travel: &self.time_travel, tool_machines: &self.tool_machines, extension: PhantomData }
    }

    pub(crate) fn members_ctx(&mut self) -> MembersCtx<'_, A, M, InstanceExtensions> {
        MembersCtx { app: &mut self.app, mounted_policy: self.mounted_policy, stores: &mut self.stores, roster: &mut self.roster, ingress: &mut self.ingress, original_typing: &mut self.original_typing, original_emission: &mut self.original_emission, original_typed_command: &mut self.original_typed_command, original_typed_tag: &mut self.original_typed_tag, interaction: &mut self.interaction, history: &mut self.history, host_events: &mut self.host_events, txn: &mut self.txn, child_composition: &mut self.child_composition, pending: &mut self.pending, tools: &mut self.tools, media: &mut self.media, ingest: &mut self.ingest, maintenance: &mut self.maintenance, close: &mut self.close, tool_runs: &mut self.tool_runs, time_travel: &mut self.time_travel, tool_machines: &mut self.tool_machines, extension: PhantomData }
    }

    pub(crate) fn extension_ctx(&mut self) -> ExtensionCtx<'_, A, M, InstanceExtensions> {
        ExtensionCtx { app: &mut self.app, mounted_policy: self.mounted_policy, stores: &mut self.stores, roster: &mut self.roster, interaction: &mut self.interaction, history: &mut self.history, host_events: &mut self.host_events, txn: &mut self.txn, child_composition: &mut self.child_composition, pending: &mut self.pending, tools: &mut self.tools, media: &mut self.media, ingest: &mut self.ingest, tool_runs: &mut self.tool_runs, time_travel: &mut self.time_travel, tool_machines: &mut self.tool_machines, extension: PhantomData }
    }

    pub(crate) fn extension_ref(&self) -> ExtensionRef<'_, A, M, InstanceExtensions> {
        ExtensionRef { stores: &self.stores, txn: &self.txn, child_composition: &self.child_composition, tool_runs: &self.tool_runs, time_travel: &self.time_travel, provisional_revisions: self.tool_machines.provisional_revisions(), extension: PhantomData }
    }
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> VcsArtifactApp<A, M> {
    /// 🏃️ One funded turn of a typed command the caller owns, produced and admitted through the original source like a host event; laws loop it over fixture turns until the receipt answers.
    pub async fn drive_typed(&mut self, source: &mut semio_plugin_command::command_admission::original_typed_command::OriginalTypedCommandSource<A>, command: &mut Option<Box<A::Command>>, meta: &mut Option<ActionMeta>, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {
        self.dispatch_ctx().drive_runtime_typed_command(source, || command.take(), &mut None, meta, identity, cx).await
    }

    /// 🧪️ Pins the continuous tools' clock (`None`: the wall clock again), so a law types, pauses and lapses deterministically
    /// however slowly its machine runs.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn set_tool_clock_ms(&mut self, now_ms: Option<u64>) {
        self.render_ctx().set_tool_clock_ms(now_ms)
    }

    /// 🧪️ The document every render seam reads now: the committed head with every open press's and typing run's provisional
    /// leaves.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn rendered_snapshot(&self) -> Arc<A::Snapshot> {
        self.render_ref().rendered_snapshot()
    }

    /// 🧪️ The app config every render seam reads now: the committed config with every held press's config mutations.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn rendered_config(&self) -> Arc<A::Config> {
        self.render_ref().rendered_config()
    }

    /// 🕰️ Identifies the next maintenance unit before its budget is spent.
    pub fn next_maintenance_stage(&self) -> u8 {
        self.ladder_ref().next_maintenance_stage()
    }

    /// 🔍️ Read-only inspection of this instance's history-edit ledger for app-level tests.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn time_travel_ledger(&self) -> &TimeTravelLedger<A> {
        &self.time_travel
    }

    /// ⚖️ Applies one history-edit verb: delivers a pending base change first, then the verb's event with its effects.
    pub async fn apply_time_travel_action(&mut self, action: &str, args: Option<&DslValue>, meta: &ActionMeta, effects: &mut Vec<Effect>, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<TimeTravelActionOutcome, Fault> {
        self.time_travel_ctx().apply_time_travel_action(action, args, meta, effects, identity, cx).await
    }

    /// ⚖️ Applies a ledger action; absent run identity addresses the live run, explicit identity is validated.
    pub async fn apply_tool_run_action(&mut self, action: &str, args: Option<&DslValue>, meta: &ActionMeta) -> Result<ToolRunActionOutcome, Fault> {
        self.tool_run_ctx().apply_tool_run_action(action, args, meta).await
    }

}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static> VcsArtifactApp<A, M> {
    /// 🪢️ Claims a command's host-event route. While the previous gesture's tool follow alone keeps the shared command source pending, this command's own turn retires it slice by slice, as a writer does in `follow_before_writer`, instead of idling until maintenance retires it one micro-step per job session.
    pub fn capture_command_host_event_route(&mut self,meta:Option<&ActionMeta>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        loop{
            if self.lifecycle_ctx().host_event_routing_ctx().capture_original_host_event_route(meta,cx)?{return Ok(true)}
            if cx.is_cancelled()||cx.should_yield()||!self.lifecycle_ref().shared_command_source_pending_only_follow(){return Ok(false)}
            if !matches!(self.render_ctx().follow_before_writer(cx,"command")?,semio_plugin_retained_command_operation::typed_operation::ToolSettlementUnit::Advanced){return Ok(false)}
        }
    }
}
