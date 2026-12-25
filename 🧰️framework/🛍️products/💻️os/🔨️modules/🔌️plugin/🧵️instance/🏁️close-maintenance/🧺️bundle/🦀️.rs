//! 🧺️ Borrowed bundle of the close and maintenance use cases: `LifecycleCtx` and its shared twin `LifecycleRef`.
//!
//! 🪢️ The fields carry the names of the composer fields they borrow, so a method body written for the composer reads the same; `X` is the registered `InstanceExtension` list.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_instance_children::children_components::ChildComposition;
use semio_plugin_instance_docs::docs_components::{EnvelopeJobs, MediaTransfers};
use semio_plugin_instance_history::history_components::{CommandHistory, HostEvents, Transactions};
use semio_plugin_instance_jobs::jobs_components::{PendingReserved, ToolOperations};
use semio_plugin_instance_ladders::ladder_bundle::{LadderCtx, LadderRef};
use semio_plugin_instance_ladders::ladders_components::{CloseCursors, MaintenanceCursors};
use semio_plugin_instance_initialization::services::OriginalControllerClose;
use semio_plugin_instance_original_typing::OriginalTypingDispatch;
use semio_plugin_instance_render::render_bundle::{RenderCtx, RenderRef};
use semio_plugin_instance_stores::stores_components::{ActionIngress, ConstructorState, InstanceStores, LocalInteraction, PeerRoster};
use semio_plugin_job::original_emission::OriginalEmissionSource;
use semio_plugin_time_travel::TimeTravelLedger;
use semio_plugin_time_travel_turns::time_travel_bundle::{TimeTravelCtx, TimeTravelRef};
use semio_plugin_tool_machine::ToolMachineRuntime;
use semio_plugin_tool_run::ToolRunLedger;
use semio_plugin_tool_run_turns::tool_run_bundle::{ToolRunCtx, ToolRunRef};
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use store::{MemberFactory, ReferenceSpaceMember};

/// 🎮️ The original typed command source one mounted instance retains for each of its two command lanes.
type OriginalTypedCommand<A> = semio_plugin_command::command_admission::original_typed_command::OriginalTypedCommandSource<A>;

/// 🧺️ The exclusive borrows the close and maintenance use cases need; built by the composer (`VcsArtifactApp::lifecycle_ctx`). `member_read_slot_terminal` carries the composer-only member read slot's drained witness, which no close step mutates.
pub struct LifecycleCtx<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X> {
    pub app: &'ctx mut A,
    pub mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1,
    pub original_controller_close: &'ctx mut Option<OriginalControllerClose<A>>,
    pub member_read_slot_terminal: bool,
    pub constructor: &'ctx mut ConstructorState<A>,
    pub stores: &'ctx mut InstanceStores<A>,
    pub roster: &'ctx mut PeerRoster<A>,
    pub ingress: &'ctx mut ActionIngress,
    pub original_typing: &'ctx mut OriginalTypingDispatch<A>,
    pub original_emission: &'ctx mut OriginalEmissionSource<A>,
    pub original_typed_command: &'ctx mut OriginalTypedCommand<A>,
    pub original_host_event_command: &'ctx mut OriginalTypedCommand<A>,
    pub original_command_scope: &'ctx mut semio_plugin_instance_dispatch::host_event_routing::CommandLease,
    pub original_host_event_scope: &'ctx mut Option<(semio_framework_job::OriginalSourceBinding, (semio_framework_value::retained_clone::NativeAllocationIdentity, u64))>,
    pub original_typed_tag: &'ctx mut ManuallyDrop<Option<semio_plugin_tool_machine::ToolTag>>,
    pub original_typed_tag_close: &'ctx mut semio_framework_value::retained_clone::RetainedCloneClose,
    pub interaction: &'ctx mut LocalInteraction<A>,
    pub history: &'ctx mut CommandHistory<A>,
    pub host_events: &'ctx mut HostEvents,
    pub txn: &'ctx mut Transactions<A>,
    pub child_composition: &'ctx mut ChildComposition<M>,
    pub pending: &'ctx mut PendingReserved<A>,
    pub tools: &'ctx mut ToolOperations<A>,
    pub media: &'ctx mut MediaTransfers<A>,
    pub ingest: &'ctx mut EnvelopeJobs<A, M>,
    pub maintenance: &'ctx mut MaintenanceCursors,
    pub close: &'ctx mut CloseCursors<A, M>,
    pub tool_runs: &'ctx mut ToolRunLedger<A>,
    pub time_travel: &'ctx mut TimeTravelLedger<A>,
    pub tool_machines: &'ctx mut ToolMachineRuntime<A::Snapshot, A::Mutation, A::Config, A::ConfigMutation>,
    pub extension: PhantomData<fn() -> X>,
}

/// 🔍️ The shared borrows the close and maintenance `&self` use cases need (`Copy`: every field is a shared reference).
pub struct LifecycleRef<'v, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X> {
    pub app: &'v A,
    pub original_controller_close: &'v Option<OriginalControllerClose<A>>,
    pub member_read_slot_terminal: bool,
    pub constructor: &'v ConstructorState<A>,
    pub stores: &'v InstanceStores<A>,
    pub roster: &'v PeerRoster<A>,
    pub ingress: &'v ActionIngress,
    pub original_typing: &'v OriginalTypingDispatch<A>,
    pub original_emission: &'v OriginalEmissionSource<A>,
    pub original_typed_command: &'v OriginalTypedCommand<A>,
    pub original_host_event_command: &'v OriginalTypedCommand<A>,
    pub original_command_scope: &'v semio_plugin_instance_dispatch::host_event_routing::CommandLease,
    pub original_host_event_scope: &'v Option<(semio_framework_job::OriginalSourceBinding, (semio_framework_value::retained_clone::NativeAllocationIdentity, u64))>,
    pub original_typed_tag: &'v ManuallyDrop<Option<semio_plugin_tool_machine::ToolTag>>,
    pub original_typed_tag_close: &'v semio_framework_value::retained_clone::RetainedCloneClose,
    pub interaction: &'v LocalInteraction<A>,
    pub history: &'v CommandHistory<A>,
    pub host_events: &'v HostEvents,
    pub txn: &'v Transactions<A>,
    pub child_composition: &'v ChildComposition<M>,
    pub pending: &'v PendingReserved<A>,
    pub tools: &'v ToolOperations<A>,
    pub media: &'v MediaTransfers<A>,
    pub ingest: &'v EnvelopeJobs<A, M>,
    pub maintenance: &'v MaintenanceCursors,
    pub close: &'v CloseCursors<A, M>,
    pub tool_runs: &'v ToolRunLedger<A>,
    pub time_travel: &'v TimeTravelLedger<A>,
    pub tool_machines: &'v ToolMachineRuntime<A::Snapshot, A::Mutation, A::Config, A::ConfigMutation>,
    pub extension: PhantomData<fn() -> X>,
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X> Clone for LifecycleRef<'_, A, M, X> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X> Copy for LifecycleRef<'_, A, M, X> {}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X> LifecycleCtx<'_, A, M, X> {
    /// 👁️ The shared twin over the same borrows, for the `&self` members.
    pub fn shared(&self) -> LifecycleRef<'_, A, M, X> {
        LifecycleRef { app: &*self.app, original_controller_close: &*self.original_controller_close, member_read_slot_terminal: self.member_read_slot_terminal, constructor: &*self.constructor, stores: &*self.stores, roster: &*self.roster, ingress: &*self.ingress, original_typing: &*self.original_typing, original_emission: &*self.original_emission, original_typed_command: &*self.original_typed_command, original_host_event_command: &*self.original_host_event_command, original_command_scope: &*self.original_command_scope, original_host_event_scope: &*self.original_host_event_scope, original_typed_tag: &*self.original_typed_tag, original_typed_tag_close: &*self.original_typed_tag_close, interaction: &*self.interaction, history: &*self.history, host_events: &*self.host_events, txn: &*self.txn, child_composition: &*self.child_composition, pending: &*self.pending, tools: &*self.tools, media: &*self.media, ingest: &*self.ingest, maintenance: &*self.maintenance, close: &*self.close, tool_runs: &*self.tool_runs, time_travel: &*self.time_travel, tool_machines: &*self.tool_machines, extension: PhantomData }
    }

    /// 🖼️ Reborrows the `render` bundle.
    pub fn render_ctx(&mut self) -> RenderCtx<'_, A, M, X> {
        RenderCtx { app: &mut *self.app, mounted_policy: self.mounted_policy, stores: &mut *self.stores, roster: &mut *self.roster, interaction: &mut *self.interaction, history: &mut *self.history, child_composition: &mut *self.child_composition, pending: &mut *self.pending, tools: &mut *self.tools, ingest: &mut *self.ingest, tool_runs: &mut *self.tool_runs, time_travel: &mut *self.time_travel, tool_machines: &mut *self.tool_machines, extension: PhantomData }
    }

    /// ⏪️ Reborrows the `time_travel` bundle.
    pub fn time_travel_ctx(&mut self) -> TimeTravelCtx<'_, A, M, X> {
        TimeTravelCtx { app: &mut *self.app, mounted_policy: self.mounted_policy, stores: &mut *self.stores, roster: &mut *self.roster, interaction: &mut *self.interaction, history: &mut *self.history, host_events: &mut *self.host_events, txn: &mut *self.txn, child_composition: &mut *self.child_composition, pending: &mut *self.pending, tools: &mut *self.tools, media: &mut *self.media, ingest: &mut *self.ingest, tool_runs: &mut *self.tool_runs, time_travel: &mut *self.time_travel, tool_machines: &mut *self.tool_machines, extension: PhantomData }
    }

    /// ⏯️ Reborrows the `tool_run` bundle.
    pub fn tool_run_ctx(&mut self) -> ToolRunCtx<'_, A, M, X> {
        ToolRunCtx { app: &mut *self.app, mounted_policy: self.mounted_policy, stores: &mut *self.stores, roster: &mut *self.roster, interaction: &mut *self.interaction, history: &mut *self.history, child_composition: &mut *self.child_composition, pending: &mut *self.pending, tools: &mut *self.tools, ingest: &mut *self.ingest, tool_runs: &mut *self.tool_runs, time_travel: &mut *self.time_travel, tool_machines: &mut *self.tool_machines, extension: PhantomData }
    }

    /// 🪜️ Reborrows the `ladders` bundle.
    pub fn ladder_ctx(&mut self) -> LadderCtx<'_, A, M, X> {
        LadderCtx { app: &mut *self.app, mounted_policy: self.mounted_policy, stores: &mut *self.stores, roster: &mut *self.roster, ingress: &mut *self.ingress, interaction: &mut *self.interaction, history: &mut *self.history, host_events: &mut *self.host_events, txn: &mut *self.txn, child_composition: &mut *self.child_composition, pending: &mut *self.pending, tools: &mut *self.tools, media: &mut *self.media, ingest: &mut *self.ingest, maintenance: &mut *self.maintenance, close: &mut *self.close, tool_runs: &mut *self.tool_runs, time_travel: &mut *self.time_travel, tool_machines: &mut *self.tool_machines, extension: PhantomData }
    }
}

impl<'v, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X> LifecycleRef<'v, A, M, X> {
    /// 🎨️ Shares the `render` view of the same borrows.
    pub fn render_ref(&self) -> RenderRef<'v, A, M, X> {
        RenderRef { app: self.app, stores: self.stores, history: self.history, child_composition: self.child_composition, tools: self.tools, ingest: self.ingest, time_travel: self.time_travel, tool_machines: self.tool_machines, extension: PhantomData }
    }

    /// ⌛️ Shares the `time_travel` view of the same borrows.
    pub fn time_travel_ref(&self) -> TimeTravelRef<'v, A, M, X> {
        TimeTravelRef { stores: self.stores, txn: self.txn, child_composition: self.child_composition, tool_runs: self.tool_runs, time_travel: self.time_travel, extension: PhantomData }
    }

    /// 🎞️ Shares the `tool_run` view of the same borrows.
    pub fn tool_run_ref(&self) -> ToolRunRef<'v, A, M, X> {
        ToolRunRef { stores: self.stores, child_composition: self.child_composition, tool_runs: self.tool_runs, provisional_revisions: self.tool_machines.provisional_revisions(), extension: PhantomData }
    }

    /// 📶️ Shares the `ladders` view of the same borrows.
    pub fn ladder_ref(&self) -> LadderRef<'v, A, M, X> {
        LadderRef { app: self.app, stores: self.stores, roster: self.roster, ingress: self.ingress, interaction: self.interaction, history: self.history, txn: self.txn, child_composition: self.child_composition, pending: self.pending, tools: self.tools, media: self.media, ingest: self.ingest, maintenance: self.maintenance, close: self.close, tool_runs: self.tool_runs, time_travel: self.time_travel, tool_machines: self.tool_machines, extension: PhantomData }
    }
}
