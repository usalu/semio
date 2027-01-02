//! 🏏️ Staged `actions` members of the `instance-commands` use cases, as methods of the borrowed bundle (WP7 of the instance family).
//!
//! 🚦️ Action and command dispatch, the addressed action preview and the agent lane preview.
use semio_plugin_decl_emission::{ActionMeta, ChildEmit, Emit};
use semio_plugin_command::command_admission::AdmittedToolCommand;
use semio_plugin_job::{AgentLaneCarriage, AgentLanePublication, EmitWire, agent_lane_carriage, agent_lane_no_effect_fault, agent_lane_uncarried_fault, agent_lane_view_only_fault};
use semio_framework::{ActionKind, AppRole, Fault, FaultCode, FaultFrom, FaultOrigin, REVERT_TO_COMMAND_ACTION_ID, SET_ACTIVE_TOOL_ACTION_ID, SET_ACTIVE_UTILITY_ACTION_ID};
#[cfg(any(test, feature = "artifact-app-testing"))]
use std::sync::Arc;
use semio_plugin_decl_app::{ArtifactApp, ArtifactOwnedContextHandle};
use semio_plugin_decl_viewer_actions::viewer_rejects_action;
use semio_plugin_operation::{ArtifactDocumentAuthority, CANCEL_TYPED_OPERATION_ACTION_ID, ToolOperationKey};
use semio_plugin_decl_media::ArtifactOutputChunks;
/// 🔗️ Funded typing-before units one host turn chains while the grant pays them and the caller neither cancels nor yields.
const TYPING_UNITS_PER_TURN:usize=128;
const TYPED_UNITS_PER_TURN:usize=128;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use semio_plugin_decl_app::tool_contract::{ArtifactOwnedToolJobContext, ArtifactOwnedToolJobInputs, ArtifactOwnedToolJobRequest, ArtifactOwnedToolJobSnapshots, ArtifactToolCompletion, artifact_owned_tool_job_context_identity_digest};
use semio_plugin_decl_tool_records::ArtifactToolRawInput;
use pack::snapshot::ArtifactPack;
use semio_plugin_decl_views::ArtifactView;
use std::collections::BTreeMap;
use semio_plugin_command::{CATALOGUE_EXAMPLE_ACTION_ID, PURE_HISTORY_UNAVAILABLE_CODE};
use semio_plugin_decl_views::child_view::ChildContentView;
use crate::command_bundle::CommandCtx;
use semio_framework_value::DslValue;
use std::future::Future;
use semio_plugin_job::reserved_jobs::{HISTORY_ACTION_IDS, is_framework_reserved_action_id};
use semio_plugin_instance_extension::InstanceExtension;

fn retained_action_v1<'a>(requested: &str, retained: &'a Option<String>) -> Option<&'a str> {
    retained.as_deref().filter(|action| *action == requested)
}

/// 🐚️ Whether the shell, never the program, performs `verb` — the document transfer pair, the media and snapshot downloads and the graph fit, whether the surface addressed them as an action or as a command.
pub(crate) fn shell_owned_verb(verb: &str) -> bool {
    semio_framework::is_media_file_export_action(verb) || matches!(verb, semio_framework::EXPORT_ARTIFACT_DOCUMENT_ACTION_ID | semio_framework::IMPORT_ARTIFACT_DOCUMENT_ACTION_ID | semio_framework::EXPORT_PLAYBACK_FILE_ACTION_ID | semio_framework::EXPORT_SNAPSHOT_FILE_ACTION_ID | semio_framework::SAVE_ARTIFACT_FILE_ACTION_ID | semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID | semio_framework::NODE_GRAPH_FIT_ACTION_ID)
}
use semio_framework::kernel::{InvocationResult, UiDirtyScope};
use semio_framework::manifest::{ActionInvocation as ManifestActionInvocation, CommandAddress as ManifestCommandAddress, CommandOwnerAddress as ManifestCommandOwnerAddress};
use std::mem::ManuallyDrop;
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::RetainedWorkOutcome;
use semio_plugin_tool_machine::ToolTag;
use semio_plugin_instance_jobs::jobs_components::ToolOperations;
use semio_plugin_instance_dispatch::dispatch_emit;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_plugin_window_kits::validate_ui_dispatch_classification;
use semio_ui_contract::*;
use crate::commands_instance_root::framework_reserved_action_kind;
use semio_plugin_instance_docs::docs_instance_root::artifact_handle_of;
use semio_plugin_instance_docs::docs_instance_root::viewer_read_only_fault;

/// 📚️ Opens the catalogue for an undeclared route or an explicit Viewer view command without an authored tool.
fn catalogue_example_fallback(action: &str, role: AppRole, has_action: bool, command: Option<ActionKind>, has_tool: bool) -> bool {
    action == CATALOGUE_EXAMPLE_ACTION_ID && !has_action && !has_tool
        && (command.is_none() || (role == AppRole::Viewer && command == Some(ActionKind::View)))
}

#[cfg(test)]
mod catalogue_tests {
    use super::*;

    #[test]
    fn catalogue_route_respects_explicit_viewer_and_authored_tool_ownership() {
        for row in include_str!("🔣️catalogue-route.tsv").lines() {
            let fields: Vec<_> = row.split('\t').collect();
            let role = if fields[0] == "viewer" { AppRole::Viewer } else { AppRole::Editor };
            let kind = match fields[3] { "view" => Some(ActionKind::View), "mutation" => Some(ActionKind::Mutation), _ => None };
            let actual = catalogue_example_fallback(fields[1], role, fields[2] == "true", kind, fields[4] == "true");
            assert_eq!(actual, fields[5] == "true", "{row}");
        }
    }
}

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static, X: InstanceExtension> CommandCtx<'ctx, A, M, X> {
    async fn drive_original_host_configuration(&mut self,action:&str,kind:ActionKind,source:&mut semio_plugin_instance_stores::action_ingress::ActionIngressSource,metadata:&mut Option<ActionMeta>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure>{
        let declaration=A::original_host_configuration(action).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"host action has no original producer declaration"))?;
        let args=if source.assembled.is_some(){&mut source.assembled}else if source.prepared.is_some(){&mut source.prepared}else{&mut source.args};
        if !self.original_emission.admit_host(declaration,action,args,self.stores.store.content_revision_now(),cx)?{cx.note_silent_gate("host-route#1",None);return Ok(None)}
        if let Some(meta)=metadata.as_ref(){if !self.original_emission.pin_host_metadata(meta,cx)?{cx.note_silent_gate("host-route#2",None);return Ok(None)}}
        {let mut typed: semio_plugin_instance_typed_ops::typed_bundle::TypedCtx<'_,A,M,X> = semio_plugin_instance_typed_ops::typed_bundle::TypedCtx {app:&mut *self.app,mounted_policy:self.mounted_policy,stores:&mut *self.stores,roster:&mut *self.roster,interaction:&mut *self.interaction,history:&mut *self.history,host_events:&mut *self.host_events,txn:&mut *self.txn,child_composition:&mut *self.child_composition,pending:&mut *self.pending,tools:&mut *self.tools,media:&mut *self.media,ingest:&mut *self.ingest,tool_runs:&mut *self.tool_runs,time_travel:&mut *self.time_travel,tool_machines:&mut *self.tool_machines,extension:std::marker::PhantomData};
        if typed.prepare_original_tool_dispatch(action,self.original_emission.host_args(),metadata,&mut *self.original_typing,&mut source.original_typing_control_ready,&mut source.original_tool_tag,&mut source.original_tool_tag_ready,&mut source.original_tool_dispatch,identity,cx).await?.is_none(){cx.note_silent_gate("host-route#3",None);return Ok(None)}}
        if source.original_tool_dispatch==Some(true){if !self.original_emission.finish_empty_host(action,metadata,cx)?{cx.note_silent_gate("host-route#4",None);return Ok(None)}return self.drive_original_emission(cx).await}
        if !self.original_emission.pin_host_base(self.stores.store.content_revision_now(),cx)?{cx.note_silent_gate("host-route#5",None);return Ok(None)}
        let meta=metadata.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original host metadata was not restored after typing"))?;
        if !self.original_emission.advance_host(cx)?{cx.note_silent_gate("host-route#6",None);return Ok(None)}
        if matches!(source.original_tool_tag,Some(ToolTag::Scrub(_))){
            let bytes=std::mem::size_of::<(ToolTag,Option<ToolTag>,Option<semio_plugin_tool_machine::ScrubTag>,bool)>();
            let p=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};
            if !cx.is_cancelled()&&!cx.should_yield()&&cx.fuel_remaining()>=1&&p.fits(cx.retained_grant()){cx.consume_retained(p)?;cx.consume_fuel(1);let Some(ToolTag::Scrub(tag))=source.original_tool_tag.take()else{unreachable!()};source.original_press_tag=Some(tag);source.original_press_selected=true;}
            cx.note_silent_gate("host-route#press-tag-selected",None);return Ok(None)
        }
        if source.original_press_selected&&source.original_press_result.is_none(){
            let mut render=semio_plugin_instance_render::render_bundle::RenderCtx::<A,M,X>{app:&mut *self.app,mounted_policy:self.mounted_policy,stores:&mut *self.stores,roster:&mut *self.roster,interaction:&mut *self.interaction,history:&mut *self.history,child_composition:&mut *self.child_composition,pending:&mut *self.pending,tools:&mut *self.tools,ingest:&mut *self.ingest,tool_runs:&mut *self.tool_runs,time_travel:&mut *self.time_travel,tool_machines:&mut *self.tool_machines,extension:std::marker::PhantomData};
            if render.settle_press(&mut source.original_press_tag,self.original_emission.host_base.as_ref().unwrap(),&meta.actor,self.original_emission.host_emit.as_mut().unwrap(),cx,&mut source.original_press_result)?!=semio_plugin_retained_command_operation::typed_operation::ToolSettlementUnit::Complete{cx.note_silent_gate("host-route#7",None);return Ok(None)}
        }
        if !self.original_emission.finish_host(if source.original_press_selected{source.original_press_result}else{Some(false)},metadata,cx)?{return Ok(None)}
        let previous=self.host_events.invocation_kind.replace(kind);
        let result=self.drive_original_emission(cx).await;
        self.host_events.invocation_kind=previous;
        result
    }

    pub async fn drive_original_emission(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure>{
        if self.original_emission.input.is_none()&&self.original_emission.pending(){cx.with_original_retirement(|cx|self.original_emission.close_step(cx))?;cx.note_silent_gate("emission#close-pending",None);return Ok(None)}
        let mut dispatch: semio_plugin_instance_dispatch::dispatch_bundle::DispatchCtx<'_,A,M,X> = semio_plugin_instance_dispatch::dispatch_bundle::DispatchCtx { app: &mut *self.app, mounted_policy: self.mounted_policy, stores: &mut *self.stores, roster: &mut *self.roster, interaction: &mut *self.interaction, history: &mut *self.history, host_events: &mut *self.host_events, txn: &mut *self.txn, child_composition: &mut *self.child_composition, pending: &mut *self.pending, tools: &mut *self.tools, media: &mut *self.media, ingest: &mut *self.ingest, tool_runs: &mut *self.tool_runs, time_travel: &mut *self.time_travel, tool_machines: &mut *self.tool_machines, extension: std::marker::PhantomData };
        let mut output=None;dispatch.dispatch_original_emission(&mut self.original_emission.input,&mut output,cx).await?;Ok(output)
    }

    /// 🏷️ A direct receiving intent keeps its actual continuous tag before its arguments enter the command producer.
    pub async fn capture_original_direct_tool_tag(&mut self,action:&str,args:Option<&DslValue>,metadata:&mut Option<ActionMeta>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
        if !self.original_typed_command.admit(cx)?{cx.note_silent_gate("direct-tag#admit-pending",None);return Ok(None)}
        let catalog=self.tools.declared_tools.as_ref().and_then(semio_plugin_job::original_declared_tools::DeclaredToolCatalogAlias::source).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"direct action requires its original committed tool catalog"))?;
        if !self.original_typed_command.qualify_action(catalog,action,cx)?{cx.note_silent_gate("direct-tag#qualify-pending",None);return Ok(None)}
        let mut typed: semio_plugin_instance_typed_ops::typed_bundle::TypedCtx<'_,A,M,X> = semio_plugin_instance_typed_ops::typed_bundle::TypedCtx {app:&mut *self.app,mounted_policy:self.mounted_policy,stores:&mut *self.stores,roster:&mut *self.roster,interaction:&mut *self.interaction,history:&mut *self.history,host_events:&mut *self.host_events,txn:&mut *self.txn,child_composition:&mut *self.child_composition,pending:&mut *self.pending,tools:&mut *self.tools,media:&mut *self.media,ingest:&mut *self.ingest,tool_runs:&mut *self.tool_runs,time_travel:&mut *self.time_travel,tool_machines:&mut *self.tool_machines,extension:std::marker::PhantomData};
        typed.prepare_original_tool_dispatch(action,args,metadata,&mut *self.original_typing,&mut self.original_typed_command.original_typing_ready,self.original_typed_tag,&mut self.original_typed_command.tool_tag_ready,&mut self.original_typed_command.tool_tag_dispatch,identity,cx).await
    }

    /// 🫴️ The direct receiving frame lends its retained tag into the same atomic mounted-operation handoff.
    pub async fn drive_original_direct_typed_command(&mut self,metadata:&mut Option<ActionMeta>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure>{
        let mut dispatch: semio_plugin_instance_dispatch::dispatch_bundle::DispatchCtx<'_,A,M,X> = semio_plugin_instance_dispatch::dispatch_bundle::DispatchCtx {app:&mut *self.app,mounted_policy:self.mounted_policy,stores:&mut *self.stores,roster:&mut *self.roster,interaction:&mut *self.interaction,history:&mut *self.history,host_events:&mut *self.host_events,txn:&mut *self.txn,child_composition:&mut *self.child_composition,pending:&mut *self.pending,tools:&mut *self.tools,media:&mut *self.media,ingest:&mut *self.ingest,tool_runs:&mut *self.tool_runs,time_travel:&mut *self.time_travel,tool_machines:&mut *self.tool_machines,extension:std::marker::PhantomData};
        dispatch.dispatch_typed_command_inner(self.original_typed_command,self.original_typed_tag,metadata,false,identity,cx).await
    }

    /// 📨️ Window facts queued by this dispatch (utility switches, the `hostEvent` action's own fact) reach the app through the shared original typed source before the action runs.
    async fn drive_host_events(&mut self,action:&str,source:&semio_plugin_instance_stores::action_ingress::ActionIngressSource,source_meta:&Option<ActionMeta>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<Option<InvocationResult>>,semio_framework_job::OriginalTurnFailure>{
        let meta=source_meta.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original action metadata source is absent"))?;
        let args=source.assembled.as_ref().or(source.prepared.as_ref()).or(source.args.as_ref());
        let mut dispatch: semio_plugin_instance_dispatch::dispatch_bundle::DispatchCtx<'_,A,M,X> = semio_plugin_instance_dispatch::dispatch_bundle::DispatchCtx {app:&mut *self.app,mounted_policy:self.mounted_policy,stores:&mut *self.stores,roster:&mut *self.roster,interaction:&mut *self.interaction,history:&mut *self.history,host_events:&mut *self.host_events,txn:&mut *self.txn,child_composition:&mut *self.child_composition,pending:&mut *self.pending,tools:&mut *self.tools,media:&mut *self.media,ingest:&mut *self.ingest,tool_runs:&mut *self.tool_runs,time_travel:&mut *self.time_travel,tool_machines:&mut *self.tool_machines,extension:std::marker::PhantomData};
        Ok(match Box::pin(dispatch.host_event_turn(self.original_typed_command,action,args,meta,identity,cx)).await?{
            semio_plugin_instance_dispatch::dispatch_host_events::HostEventTurn::Idle=>None,
            semio_plugin_instance_dispatch::dispatch_host_events::HostEventTurn::Pending=>Some(None),
            semio_plugin_instance_dispatch::dispatch_host_events::HostEventTurn::Reply(result)=>Some(Some(result)),
        })
    }

    /// 🔗️ One advance chains the typed source's funded units up to the handoff (receipt construction and the final handoff keep their own turns) while each pays progress, instead of one unit per host turn.
    pub async fn drive_original_typed_command(&mut self,tool_tag:&mut Option<ToolTag>,metadata:&mut Option<ActionMeta>,commit_witness:bool,window_selection:bool,picker_custody:bool,mounted_origin:Option<semio_framework::kernel::MountedUiActionOrigin>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure>{
        if (mounted_origin.is_some() || self.original_typed_command.mounted_origin.is_some()) && !self.original_typed_command.bind_mounted_origin(mounted_origin,cx)? { return Ok(None); }
        if (picker_custody || self.original_typed_command.picker_custody.is_some()) && !self.original_typed_command.bind_picker_custody(picker_custody,cx)? { return Ok(None); }
        if (window_selection || self.original_typed_command.window_selection.is_some()) && !self.original_typed_command.bind_window_selection(window_selection,cx)? { return Ok(None); }
        for unit in 0..TYPED_UNITS_PER_TURN{
            let(progress,work)=(cx.retained_progress(),cx.original_work_units_spent());
            if unit>0{semio_framework_job::StepLedger::clear_silent_gate()}
            let mut dispatch: semio_plugin_instance_dispatch::dispatch_bundle::DispatchCtx<'_,A,M,X> = semio_plugin_instance_dispatch::dispatch_bundle::DispatchCtx { app: &mut *self.app, mounted_policy: self.mounted_policy, stores: &mut *self.stores, roster: &mut *self.roster, interaction: &mut *self.interaction, history: &mut *self.history, host_events: &mut *self.host_events, txn: &mut *self.txn, child_composition: &mut *self.child_composition, pending: &mut *self.pending, tools: &mut *self.tools, media: &mut *self.media, ingest: &mut *self.ingest, tool_runs: &mut *self.tool_runs, time_travel: &mut *self.time_travel, tool_machines: &mut *self.tool_machines, extension: std::marker::PhantomData };
            let reply=dispatch.dispatch_typed_command_inner(self.original_typed_command,tool_tag,metadata,commit_witness,identity,cx).await?;
            if reply.is_some(){return Ok(reply)}
            if self.original_typed_command.receipt.is_some()||cx.is_cancelled()||cx.should_yield()||(cx.retained_progress()==progress&&cx.original_work_units_spent()==work){break}
        }
        Ok(None)
    }

    /// 🎯️ The declared original producer and authentic catalog lease prepare one exact typed command across retries.
    pub async fn prepare_original_typed_action(&mut self,action:&str,args:&mut Option<DslValue>,fault:&mut Option<Fault>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let prepared=self.advance_original_typed_action(action,args,fault,cx).await;
        if prepared.is_err(){self.original_typed_command.abandon();}
        prepared
    }

    async fn advance_original_typed_action(&mut self,action:&str,args:&mut Option<DslValue>,fault:&mut Option<Fault>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if !self.original_typed_command.admit(cx)?{cx.note_silent_gate("typed-action#admit-pending",None);return Ok(false)}
        if !self.original_typed_command.command_ready(){let factory=A::original_action_command_producer().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"application has no declared original native action command producer"))?;if !self.original_typed_command.produce_action(factory,action,args,fault,cx)?{cx.note_silent_gate("typed-action#produce-pending",None);return Ok(false)}}
        self.prepare_original_typed_admission(cx).await
    }

    pub async fn prepare_original_typed_admission(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let verb=A::command_id(self.original_typed_command.command.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original command admission requires its typed receiver output"))?).await;
        let catalog=self.tools.declared_tools.as_ref().and_then(semio_plugin_job::original_declared_tools::DeclaredToolCatalogAlias::source).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"native command requires its original committed tool catalog"))?;
        self.original_typed_command.admit_wire(catalog,verb,cx)
    }

    /// 🔗️ Chains the typed source's admission units (argument selection, production, wire admission) within one advance while each pays progress.
    async fn prepare_original_action_source(&mut self,action:&str,source:&mut semio_plugin_instance_stores::action_ingress::ActionIngressSource,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        for unit in 0..TYPED_UNITS_PER_TURN{
            let(progress,work)=(cx.retained_progress(),cx.original_work_units_spent());
            if unit>0{semio_framework_job::StepLedger::clear_silent_gate()}
            if self.prepare_original_action_source_unit(action,source,cx).await?{return Ok(true)}
            if cx.is_cancelled()||cx.should_yield()||(cx.retained_progress()==progress&&cx.original_work_units_spent()==work){break}
        }
        Ok(false)
    }

    async fn prepare_original_action_source_unit(&mut self,action:&str,source:&mut semio_plugin_instance_stores::action_ingress::ActionIngressSource,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if !self.original_typed_command.admit(cx)?{cx.note_silent_gate("action-source#admit-pending",None);return Ok(false)}
        let Some(kind)=self.original_typed_command.select_argument(source.assembled.is_some(),source.prepared.is_some(),cx)?else{cx.note_silent_gate("action-source#select-argument-pending",None);return Ok(false)};
        let semio_plugin_instance_stores::action_ingress::ActionIngressSource{action:retained,assembled,prepared,args,fault,..}=source;
        let action=retained_action_v1(action,retained).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"retained action differs from its original request"))?;
        self.prepare_original_typed_action(action,match kind{0=>assembled,1=>prepared,2=>args,_=>return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original action argument selection changed").into())},fault,cx).await
    }

    /// 🧱️ Dispatches one action; the received-action state machine sits behind one boxed future so the layout depth of the `handle_action` chain stays bounded however many layers are added below.
    pub async fn dispatch_action(&mut self, action: &str, source_args: &mut Option<DslValue>, original_fault: &mut Option<Fault>, commit_witness:bool, window_selection:bool, picker_custody:bool, mounted_origin:Option<semio_framework::kernel::MountedUiActionOrigin>, meta: &mut Option<ActionMeta>, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {
        let Some(slot)=self.ingress.stage_action_source(action, source_args, original_fault, cx)?else{cx.note_silent_gate("action-route#stage-source-pending",None);return Ok(None)};
        let Some(mut source)=self.ingress.action_ingress_sources.get_mut(slot).unwrap().loan_source(cx)?else{cx.note_silent_gate("action-route#loan-source-pending",None);return Ok(None)};
        let result=match self.original_typed_command.refused_turn(cx){Some(turn)=>turn,None=>{let outcome=Box::pin(self.dispatch_action_received(action,&mut source,commit_witness,window_selection,picker_custody,mounted_origin,meta,identity,cx)).await;self.original_typed_command.settle_refusal(outcome)}};
        if result.is_err(){self.original_typed_command.abandon();}
        let terminal=!matches!(&result,Ok(None));
        self.ingress.action_ingress_sources.get_mut(slot).unwrap().return_source(std::mem::ManuallyDrop::into_inner(source),terminal);
        if terminal{self.ingress.pending_action_ingress_identity=None;}
        result
    }

    fn typed_with_original_typing(&mut self)->(semio_plugin_instance_typed_ops::typed_bundle::TypedCtx<'_,A,M,X>,&mut semio_plugin_instance_original_typing::OriginalTypingDispatch<A>){
        (semio_plugin_instance_typed_ops::typed_bundle::TypedCtx{app:&mut *self.app,mounted_policy:self.mounted_policy,stores:&mut *self.stores,roster:&mut *self.roster,interaction:&mut *self.interaction,history:&mut *self.history,host_events:&mut *self.host_events,txn:&mut *self.txn,child_composition:&mut *self.child_composition,pending:&mut *self.pending,tools:&mut *self.tools,media:&mut *self.media,ingest:&mut *self.ingest,tool_runs:&mut *self.tool_runs,time_travel:&mut *self.time_travel,tool_machines:&mut *self.tool_machines,extension:std::marker::PhantomData::<fn()->X>},&mut *self.original_typing)
    }

    pub async fn prepare_action_typing_before(&mut self,action:&str,source:&mut semio_plugin_instance_stores::action_ingress::ActionIngressSource,metadata:&mut Option<ActionMeta>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if source.original_typing_ready{return Ok(true)}let args=source.assembled.as_ref().or(source.prepared.as_ref()).or(source.args.as_ref());let(mut typed,typing)=self.typed_with_original_typing();
        let mut advanced=false;
        for _ in 0..TYPING_UNITS_PER_TURN{
            let(progress,work)=(cx.retained_progress(),cx.original_work_units_spent());
            if Box::pin(typed.advance_original_typing_before(action,args,metadata,typing,identity,cx)).await?{advanced=true;break}
            if cx.is_cancelled()||cx.should_yield()||(cx.retained_progress()==progress&&cx.original_work_units_spent()==work){break}
        }
        if !advanced{cx.note_silent_gate("typing-before#advance-pending",None);return Ok(false)}
        typing.finish_into(&mut source.original_typing_ready,&mut source.original_tool_dispatch,metadata,cx)
    }

    pub async fn prepare_action_tool_dispatch(&mut self,action:&str,source:&mut semio_plugin_instance_stores::action_ingress::ActionIngressSource,metadata:&mut Option<ActionMeta>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
        let args=source.assembled.as_ref().or(source.prepared.as_ref()).or(source.args.as_ref());let(mut typed,typing)=self.typed_with_original_typing();
        Box::pin(typed.prepare_original_tool_dispatch(action,args,metadata,typing,&mut source.original_typing_control_ready,&mut source.original_tool_tag,&mut source.original_tool_tag_ready,&mut source.original_tool_dispatch,identity,cx)).await
    }

    async fn dispatch_action_received(&mut self,action:&str,source:&mut semio_plugin_instance_stores::action_ingress::ActionIngressSource,commit_witness:bool,window_selection:bool,picker_custody:bool,mounted_origin:Option<semio_framework::kernel::MountedUiActionOrigin>,source_meta:&mut Option<ActionMeta>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure>{
        if self.host_events.resumes.in_flight(){cx.note_silent_gate("action-received#host-events-resume-in-flight",None);return Ok(None)}
        if let Some(meta)=source_meta.as_ref(){meta.admit_document_revision(&self.stores.store.content_revision_now(),self.tools.live_runtime_instance_id)?;}
        if self.host_events.delivering{if let Some(turn)=self.drive_host_events(action,source,source_meta,identity,cx).await?{return Ok(turn)}}
        if self.original_emission.abandoned_by(action){cx.with_original_retirement(|cx|self.original_emission.close_step(cx))?;cx.note_silent_gate("action-received#emission-abandoned-close",None);return Ok(None)}
        if self.original_emission.host_active(){
            let kind=self.tools.registry.get(action).ok_or_else(||Fault::from("original host classification lost its registered action"))?.kind;
            return self.drive_original_host_configuration(action,kind,source,source_meta,identity,cx).await;
        }
        if self.original_typing.pending(){if self.original_typing.control_pass(){if self.prepare_action_tool_dispatch(action,source,source_meta,identity,cx).await?.is_none(){cx.note_silent_gate("action-received#control-pass-tool-dispatch-pending",None);return Ok(None)}}else if !self.prepare_action_typing_before(action,source,source_meta,identity,cx).await?{cx.note_silent_gate("action-received#typing-before-pending",None);return Ok(None)}if source.original_tool_dispatch==Some(true){self.original_emission.admit_empty(action,source_meta,cx)?;cx.note_silent_gate("action-received#typing-tool-dispatch-settled",None);return Ok(None)}}
        if self.original_emission.input.is_some()||self.tools.original_emission_admission.is_some()||self.tools.original_emission_receipt.is_some(){return self.drive_original_emission(cx).await}
        if self.original_typed_command.held_by_intent()&&self.original_typed_command.pending(){cx.note_silent_gate("action-received#intent-in-admission",None);return Ok(None)}
        if self.original_typed_command.abandoned(){self.original_typed_command.admit(cx)?;return Ok(None)}
        if self.original_typed_command.input_ready()||self.original_typed_command.receipt.is_some()||self.original_typed_command.metadata.is_some(){return self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,commit_witness,window_selection,picker_custody,mounted_origin,identity,cx).await}
        if self.original_typed_command.production_pending(){if !self.prepare_original_action_source(action,source,cx).await?{cx.note_silent_gate("action-received#production-source-pending",None);return Ok(None)}return self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,commit_witness,window_selection,picker_custody,mounted_origin,identity,cx).await}
        let meta=source_meta.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original action metadata source is absent"))?;
        let args=source.assembled.as_ref().or(source.prepared.as_ref()).or(source.args.as_ref());
        if A::ROLE == AppRole::Viewer && viewer_rejects_action(action) {
            return Err((viewer_read_only_fault(action)).into());
        }
        if action == CANCEL_TYPED_OPERATION_ACTION_ID {
            return self.tools.dispatch_operation_cancellation(args, meta).await.map(Some).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        if action == semio_framework::kernel::BEGIN_FILE_IMPORT_STAGING_ACTION_ID || action == semio_framework::kernel::CANCEL_FILE_IMPORT_STAGING_ACTION_ID {
            if self.tools.live_runtime_instance_id != Some(meta.instance_id) { return Err(Fault::from("file import staging does not belong to its original mounted app instance").into()); }
            let Some(DslValue::Object(entries)) = args else { return Err(Fault::from("invalid file import staging control arguments").into()); };
            if entries.len() != 2 { return Err(Fault::from("invalid file import staging control arguments").into()); }
            let run = args.and_then(|value| value.get("importRun")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("missing importRun"))?;
            let target = args.and_then(|value| value.get("importAction")).and_then(DslValue::as_str).ok_or_else(|| Fault::from("missing importAction"))?;
            if self.tools.registry.get(target).is_none() && self.tools.registry.get_command(target).is_none() { return Err(Fault::from("unknown file import staging action").into()); }
            let scope = semio_framework::kernel::ImportStagingScope { actor: meta.actor.as_str(), instance: meta.instance_id, action: target };
            let map_refusal = |refusal: semio_framework::kernel::ImportStagingRefusal| refusal.params().into_iter().fold(Fault::new(FaultOrigin::Framework, FaultCode::new(refusal.code()), refusal.message()), |fault, (name, value)| fault.with_param(name, value));
            let cancelled = if action == semio_framework::kernel::BEGIN_FILE_IMPORT_STAGING_ACTION_ID { self.ingest.import_staging.begin_run(run, scope).map_err(map_refusal)?; false } else { self.ingest.import_staging.abort_run(run, scope).map_err(map_refusal)? };
            let mut result = ToolOperations::<A>::empty_result(action, meta, Vec::new(), Vec::new(), UiDirtyScope::None).await;
            if action == semio_framework::kernel::CANCEL_FILE_IMPORT_STAGING_ACTION_ID { result.output = DslValue::Object(vec![("cancelled".into(), DslValue::Bool(cancelled))]); }
            return Ok(Some(result));
        }
        self.as_time_travel().dismiss_refused_reprojection(action);
        if let Some(fault) = self.ingest.document_loading_refusal(&*self.tools, action, X::admitted_while_loading(action)) {
            return Err((fault).into());
        }
        if self.time_travel.history_unavailable() && (HISTORY_ACTION_IDS.contains(&action) || action == REVERT_TO_COMMAND_ACTION_ID || X::reads_history(action)) {
            return Err((Fault::new(FaultOrigin::Framework, FaultCode::new(PURE_HISTORY_UNAVAILABLE_CODE), format!("'{action}' needs the document's history, which this head-only pure evaluation does not hold; use a live instance"))).into());
        }
        if let Some(turn)=self.drive_host_events(action,source,source_meta,identity,cx).await?{return Ok(turn)}
        if !self.prepare_action_typing_before(action,source,source_meta,identity,cx).await?{cx.note_silent_gate("action-received#late-typing-before-pending",None);return Ok(None)}
        if source.original_tool_dispatch==Some(true)&&self.tools.original_scrub_dispatch.is_none(){self.original_emission.admit_empty(action,source_meta,cx)?;cx.note_silent_gate("action-received#late-typing-tool-dispatch-settled",None);return Ok(None)}
        let meta=source_meta.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original typing restored no action metadata"))?;
        let args=source.assembled.as_ref().or(source.prepared.as_ref()).or(source.args.as_ref());
        if shell_owned_verb(action) {
            return Err((Fault::new(FaultOrigin::Framework, FaultCode::new("framework.document-transfer.shell-owned"), format!("{action} is performed by the shell, never by the program"))).into());
        }
        if X::claims_action(action) {
            return Box::pin(X::dispatch_action(&mut self.as_extension(), action, args, meta, identity, cx)).await.map(Some).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        if is_framework_reserved_action_id(action) {
            return self.dispatch_framework_reserved_action(action, source.original_arguments_mut(), meta, cx).await;
        }
        let catalogue_tool_owned = <A::Command as ::protocol::OpBinary>::TOOL_JOB_IDS.contains(&action)
            || self.tools.app_tool_registrations.contains_key(action)
            || self.tools.framework_tool_registrations.contains_key(action);
        if catalogue_example_fallback(action, A::ROLE, self.tools.registry.get(action).is_some(), self.tools.registry.get_command(action).map(|command| command.kind), catalogue_tool_owned) {
            let example_id = args.and_then(|value| value.get("exampleId")).and_then(DslValue::as_str).unwrap_or("");
            if let Some(document) = A::catalogue_example_document(example_id) {
                let body = document?;
                return self.dispatch_catalogue_example(action, &body, meta, identity, cx).await.map(Some).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
        }
        let kind = if let Some(definition) = self.tools.registry.get(action) {
            validate_ui_dispatch_classification("action", action, definition.semantics.execution.interactive_job)?;
            definition.kind
        } else if action == CATALOGUE_EXAMPLE_ACTION_ID {
            let command = self.tools.registry.get_command(action).ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.unknown-key"), format!("UI dispatch rejected unknown action key '{action}' before command construction")))?;
            validate_ui_dispatch_classification("command", action, command.semantics.execution.interactive_job)?;
            command.kind
        } else {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.unknown-key"), format!("UI dispatch rejected unknown action key '{action}' before command construction")).into());
        };
        if A::original_host_configuration(action).is_some(){return self.drive_original_host_configuration(action,kind,source,source_meta,identity,cx).await}
        if args.and_then(|value| value.get(semio_framework::kernel::IMPORT_ARGUMENT_RUN)).is_some() && self.tools.live_runtime_instance_id != Some(meta.instance_id) { return Err(Fault::from("file import staging does not belong to its original mounted app instance").into()); }
        if source.assembled.is_none(){match self.ingest.import_staging.admit_args_scoped(args,A::import_maximum_bytes(action),Some(semio_framework::kernel::ImportStagingScope { actor: meta.actor.as_str(), instance: meta.instance_id, action })).map_err(|refusal| refusal.params().into_iter().fold(Fault::new(FaultOrigin::Framework, FaultCode::new(refusal.code()), refusal.message()), |fault, (name, value)| fault.with_param(name, value)))? {
            semio_framework::kernel::ImportArguments::Staged { .. } => return Ok(Some(ToolOperations::<A>::empty_result(action, meta, Vec::new(), Vec::new(), UiDirtyScope::None).await)),
            semio_framework::kernel::ImportArguments::Whole(whole) => source.assembled=Some(whole),
            semio_framework::kernel::ImportArguments::NotAnImport => (),
        }}
        let Some(settled)=self.prepare_action_tool_dispatch(action,source,source_meta,identity,cx).await?else{cx.note_silent_gate("action-received#tool-dispatch-pending",None);return Ok(None)};
        if settled{self.original_emission.admit_empty(action,source_meta,cx)?;cx.note_silent_gate("action-received#tool-dispatch-settled",None);return Ok(None)}
        if matches!(action, SET_ACTIVE_TOOL_ACTION_ID | SET_ACTIVE_UTILITY_ACTION_ID) {
            self.original_emission.admit_empty(action,source_meta,cx)?;
            Ok(None)
        } else {
            if !self.prepare_original_action_source(action,source,cx).await?{cx.note_silent_gate("action-received#action-source-pending",None);return Ok(None)}
            self.media.require_complete_tool_operation_pipeline(self.original_typed_command.admission.as_ref().unwrap())?;
            let result=self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,commit_witness,window_selection,picker_custody,mounted_origin,identity,cx).await;
            result
        }
    }

    /// 🪪️ Resolves the addressed command kind against the receiving app or its active mode.
    async fn manifest_command_kind(&mut self, address: &ManifestCommandAddress, active_mode_id: Option<&str>) -> Result<ActionKind, semio_framework_job::OriginalTurnFailure> {
        let command_id = address.command_id.as_str();
        let owner_app_id = self.app.instance_id().await.to_string();
        let (owner, definition) = match &address.owner {
            ManifestCommandOwnerAddress::App { app_id, .. } => {
                if app_id != &owner_app_id {
                    return Err((Fault::from(format!("command '{command_id}' is not owned by app {owner_app_id}"))).into());
                }
                (format!("app {owner_app_id}"), self.tools.registry.app_command(command_id).await.ok_or_else(|| Fault::from(format!("command '{command_id}' is not owned by app {owner_app_id}")))?)
            }
            ManifestCommandOwnerAddress::Mode { app_id, mode_id, .. } => {
                if app_id != &owner_app_id || active_mode_id != Some(mode_id.as_str()) {
                    return Err((Fault::from(format!("command '{command_id}' is not owned by active mode {mode_id} of app {owner_app_id}"))).into());
                }
                (format!("mode {mode_id}"), self.tools.registry.mode_command(mode_id, command_id).await.ok_or_else(|| Fault::from(format!("command '{command_id}' is not owned by active mode {mode_id} of app {owner_app_id}")))?)
            }
            _ => return Err((Fault::from(format!("command '{command_id}' is not app- or mode-owned"))).into()),
        };
        validate_ui_dispatch_classification(&owner, command_id, definition.semantics.execution.interactive_job)?;
        Ok(definition.kind)
    }

    /// 🎯️ Validates manifest structural app/mode ownership, converts the addressed
    /// invocation arguments once into the app's typed command, and enters the typed dispatch channel.
    pub async fn dispatch_command(&mut self, address: &ManifestCommandAddress, source_args: &mut Option<DslValue>, original_fault: &mut Option<Fault>, active_mode_id: Option<&str>, commit_witness:bool, source_meta: &mut Option<ActionMeta>, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure> {
        if self.host_events.resumes.in_flight(){cx.note_silent_gate("command-route#host-events-resume-in-flight",None);return Ok(None)}
        let command_id=address.command_id.as_str();
        if commit_witness && (!matches!(&address.owner, ManifestCommandOwnerAddress::App { .. }) || matches!(command_id, "undo" | "redo" | "copy" | "cut" | "paste") || A::original_host_configuration(command_id).is_some()) {
            return Err(plugin_sdk_fault("commit witness requires an original app-owned typed command").into());
        }
        if shell_owned_verb(command_id){return Err((Fault::new(FaultOrigin::Framework, FaultCode::new("framework.document-transfer.shell-owned"), format!("{command_id} is performed by the shell, never by the program"))).into())}
        let Some(slot)=self.ingress.stage_action_source(command_id, source_args, original_fault, cx)?else{cx.note_silent_gate("command-route#stage-source-pending",None);return Ok(None)};
        let Some(mut source)=self.ingress.action_ingress_sources.get_mut(slot).unwrap().loan_source(cx)?else{cx.note_silent_gate("command-route#loan-source-pending",None);return Ok(None)};
        let result=match self.original_typed_command.refused_turn(cx){Some(turn)=>turn,None=>{let outcome:Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure>=async {
        if let Some(meta)=source_meta.as_ref(){meta.admit_document_revision(&self.stores.store.content_revision_now(),self.tools.live_runtime_instance_id)?;}
        if self.host_events.delivering{if let Some(turn)=self.drive_host_events(command_id,&source,source_meta,identity,cx).await?{return Ok(turn)}}
        if self.original_emission.host_active(){
            let kind=self.manifest_command_kind(address,active_mode_id).await?;
            return self.drive_original_host_configuration(command_id,kind,&mut source,source_meta,identity,cx).await;
        }
        if self.original_typing.pending(){if self.original_typing.control_pass(){if self.prepare_action_tool_dispatch(command_id,&mut source,source_meta,identity,cx).await?.is_none(){cx.note_silent_gate("command-route#control-pass-tool-dispatch-pending",None);return Ok(None)}}else if !self.prepare_action_typing_before(command_id,&mut source,source_meta,identity,cx).await?{cx.note_silent_gate("command-route#typing-before-pending",None);return Ok(None)}if source.original_tool_dispatch==Some(true){self.original_emission.admit_empty(command_id,source_meta,cx)?;cx.note_silent_gate("command-route#typing-tool-dispatch-settled",None);return Ok(None)}}
        if self.original_emission.input.is_some()||self.tools.original_emission_admission.is_some()||self.tools.original_emission_receipt.is_some(){return self.drive_original_emission(cx).await}
        if self.original_typed_command.abandoned(){self.original_typed_command.admit(cx)?;return Ok(None)}
        if self.original_typed_command.input_ready()||self.original_typed_command.receipt.is_some()||self.original_typed_command.metadata.is_some(){return self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,commit_witness,false,false,None,identity,cx).await}
        if self.original_typed_command.production_pending(){if !self.prepare_original_action_source(command_id,&mut source,cx).await?{cx.note_silent_gate("command-route#production-source-pending",None);return Ok(None)}return self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,commit_witness,false,false,None,identity,cx).await}
        if source_meta.is_none() { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original command metadata source is absent").into()); }
        let kind = self.manifest_command_kind(address, active_mode_id).await?;
        if A::original_host_configuration(command_id).is_some(){return self.drive_original_host_configuration(command_id,kind,&mut source,source_meta,identity,cx).await}
        if A::ROLE == AppRole::Viewer && viewer_rejects_action(command_id) {
            return Err((viewer_read_only_fault(command_id)).into());
        }
        self.as_time_travel().dismiss_refused_reprojection(command_id);
        if let Some(fault) = self.ingest.document_loading_refusal(&*self.tools, command_id, X::admitted_while_loading(command_id)) {
            return Err((fault).into());
        }
        if self.time_travel.history_unavailable() && (HISTORY_ACTION_IDS.contains(&command_id) || command_id == REVERT_TO_COMMAND_ACTION_ID || X::reads_history(command_id)) {
            return Err((Fault::new(FaultOrigin::Framework, FaultCode::new(PURE_HISTORY_UNAVAILABLE_CODE), format!("'{command_id}' needs the document's history, which this head-only pure evaluation does not hold; use a live instance"))).into());
        }
        if let Some(turn)=self.drive_host_events(command_id,&source,source_meta,identity,cx).await?{return Ok(turn)}
        if matches!(&address.owner, ManifestCommandOwnerAddress::App { .. }) && matches!(command_id, "undo" | "redo" | "copy" | "cut" | "paste") {
            if let Some(fault) = source.fault.take() { return Err(fault.into()); }
            if !self.prepare_action_typing_before(command_id, &mut source, source_meta, identity, cx).await? { cx.note_silent_gate("command-route#reserved-typing-before-pending",None); return Ok(None); }
            if source.original_tool_dispatch == Some(true) && self.tools.original_scrub_dispatch.is_none() {
                self.original_emission.admit_empty(command_id, source_meta, cx)?;
                cx.note_silent_gate("command-route#reserved-tool-dispatch-settled",None);
                return Ok(None);
            }
            let meta = source_meta.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original framework command metadata is absent"))?;
            return self.dispatch_framework_reserved_action(command_id, source.original_arguments_mut(), meta, cx).await;
        }
        let catalogue_tool_owned = <A::Command as ::protocol::OpBinary>::TOOL_JOB_IDS.contains(&command_id)
            || self.tools.app_tool_registrations.contains_key(command_id)
            || self.tools.framework_tool_registrations.contains_key(command_id);
        if catalogue_example_fallback(command_id, A::ROLE, self.tools.has_action(command_id), Some(kind), catalogue_tool_owned) {
            if !self.prepare_action_typing_before(command_id, &mut source, source_meta, identity, cx).await? { cx.note_silent_gate("command-route#example-typing-before-pending",None); return Ok(None); }
            if source.original_tool_dispatch == Some(true) && self.tools.original_scrub_dispatch.is_none() {
                self.original_emission.admit_empty(command_id, source_meta, cx)?; cx.note_silent_gate("command-route#example-tool-dispatch-settled",None); return Ok(None);
            }
            let meta = source_meta.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original typing restored no command metadata"))?;
            let args = source.assembled.as_ref().or(source.prepared.as_ref()).or(source.args.as_ref());
            let example_id = args.and_then(|value| value.get("exampleId")).and_then(DslValue::as_str).unwrap_or("");
            if let Some(document) = A::catalogue_example_document(example_id) {
                if let Some(fault) = source.fault.take() { return Err(fault.into()); }
                let body = document?;
                return self.dispatch_catalogue_example(command_id, &body, meta, identity, cx).await.map(Some).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
        }
        let meta=source_meta.as_ref().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original command metadata source is absent"))?;
        if source.assembled.is_none() {
            if source.args.as_ref().and_then(|value| value.get(semio_framework::kernel::IMPORT_ARGUMENT_RUN)).is_some() && self.tools.live_runtime_instance_id != Some(meta.instance_id) { return Err(Fault::from("file import staging does not belong to its original mounted app instance").into()); }
            match self.ingest.import_staging.admit_args_scoped(source.args.as_ref(),A::import_maximum_bytes(command_id),Some(semio_framework::kernel::ImportStagingScope { actor: meta.actor.as_str(), instance: meta.instance_id, action: command_id })).map_err(|refusal| refusal.params().into_iter().fold(Fault::new(FaultOrigin::Framework, FaultCode::new(refusal.code()), refusal.message()), |fault, (name, value)| fault.with_param(name, value)))? {
                semio_framework::kernel::ImportArguments::Staged { .. } => return Ok(Some(ToolOperations::<A>::empty_result(command_id, meta, Vec::new(), Vec::new(), UiDirtyScope::None).await)),
                semio_framework::kernel::ImportArguments::Whole(whole) => source.assembled=Some(whole),
                semio_framework::kernel::ImportArguments::NotAnImport => (),
            }
        }
        let Some(settled)=self.prepare_action_tool_dispatch(command_id,&mut source,source_meta,identity,cx).await?else{cx.note_silent_gate("command-route#tool-dispatch-pending",None);return Ok(None)};
        if settled{self.original_emission.admit_empty(command_id,source_meta,cx)?;cx.note_silent_gate("command-route#tool-dispatch-settled",None);return Ok(None)}
        if !self.prepare_original_action_source(command_id,&mut source,cx).await?{cx.note_silent_gate("command-route#action-source-pending",None);return Ok(None)}
        self.media.require_complete_tool_operation_pipeline(self.original_typed_command.admission.as_ref().unwrap())?;
        let previous_kind = self.host_events.invocation_kind.replace(kind);
        let result=self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,commit_witness,false,false,None,identity,cx).await;
        self.host_events.invocation_kind=previous_kind;
        result
        }.await;self.original_typed_command.settle_refusal(outcome)}};
        if result.is_err(){self.original_typed_command.abandon();}
        let terminal=!matches!(&result,Ok(None));
        self.ingress.action_ingress_sources.get_mut(slot).unwrap().return_source(std::mem::ManuallyDrop::into_inner(source),terminal);
        if terminal{self.ingress.pending_action_ingress_identity=None;}
        result
    }

    /// 🔐️ The agent lane's revision fill (ticket 26/09/23, G12 session 14c): a declared
    /// [`ActionArgDef::document_revision`] / [`ActionArgDef::target_revision`] argument the agent omitted is admitted against
    /// the token its rendered binding carries right now — the document's canonical revision (what every document-scoped
    /// verb compares against on this lane), or the app's own [`ArtifactApp::agent_target_revision`]; a target the app cannot
    /// resolve is refused by name. Only this lane fills: the shell lanes pass the binding's token and the app's parser
    /// refuses its absence there; the gateway admits an omission only behind a passed MCP `expectedRevision` (the
    /// document-level stale-write guard), and its prepare→invoke pair refuses a document that moved in between.
    async fn fill_agent_revisions(&mut self, address: &semio_framework::manifest::ActionAddress, arguments: &mut BTreeMap<String, DslValue>) -> Result<(), Fault> {
        let declared = self.tools.registry.addressed_action(&address.window_kind_id, &address.action_id).await.map(|action| action.args.clone()).unwrap_or_default();
        let omitted: Vec<_> = declared.into_iter().filter(|arg| !arguments.contains_key(&arg.id)).collect();
        for arg in omitted.iter() {
            let semio_framework::manifest::ArgSchema::String { format: Some(format), .. } = &arg.schema else { continue };
            let token = match format {
                semio_framework::manifest::ArgFormat::DocumentRevision => self.stores.store.content_revision().iter().map(|byte| format!("{byte:02x}")).collect::<String>(),
                semio_framework::manifest::ArgFormat::TargetRevision => {
                    self.as_render().refresh_cache().await?;
                    let render_operation = self.tools.live_render_operation(&self.mounted_policy, &*self.stores);
                    let parent_document_id = self.stores.store.envelope().id.clone();
                    let staged = DslValue::Object(arguments.iter().map(|(key, value)| (key.clone(), value.clone())).collect());
                    let (_, snapshot, _, history) = self.history.cache.as_ref().expect("cache refreshed above");
                    let doc = ArtifactView::with_render_context(snapshot.as_ref(), history.as_ref(), ChildContentView::clone(&self.child_composition.child_content_root), render_operation, &parent_document_id, None).await.with_instance(self.tools.instance_operation_owner.clone());
                    A::agent_target_revision(&address.action_id, &staged, &doc).await?.ok_or_else(|| {
                        Fault::new(
                            FaultOrigin::Framework,
                            FaultCode::new("agent.target-revision-unresolved"),
                            format!("action '{}' binds its `{}` to one addressed target and this app resolves no such target for an agent — pass the target's revision", address.action_id, arg.id),
                        )
                    })?
                }
                _ => continue,
            };
            arguments.insert(arg.id.clone(), DslValue::String(token));
        }
        Ok(())
    }

    /// 🧮️ PHASE ONE of the agent lane's two-phase contract: validate, price, and produce the ops
    /// **without applying any of them**.
    ///
    /// 🧭️ Why this cannot be `AppCommand::Command`. The shell's dispatch lane APPLIES: it runs
    /// `handle_action_invocation` → `dispatch_typed_command_inner`, which mounts a typed
    /// operation whose publication ladder commits into `self.stores.store` and mints an undo group. An
    /// agent's `action_prepare` must not do that — its own protocol commits separately
    /// (`TransactionPrepare{ops}` → `TransactionCommit`), and `RoutingArtifactChannel` caches ONE
    /// guest instance per plugin, so a prepare that applied would leave the commit applying the
    /// same edit a second time. `history_undo` (which walks back exactly one application) would
    /// then leave half the edit standing — a GREEN gate that lies, which is worse than a red one.
    ///
    /// ✅️ What it shares with the shell lane, deliberately and by call rather than by copy:
    /// the owner-qualified `ManifestActionInvocation` address, `admit_addressed_action_view`'s
    /// window projection, the mode/window-kind ownership checks `handle_action_invocation` runs,
    /// the `windowId` argument it injects, `validate_ui_dispatch_classification`'s interactive-job
    /// discipline, `A::command_from_action`, the exact retained-wire admission `dispatch_action`
    /// begins (`admit_command_wire` + `require_complete_tool_operation_pipeline`) and the app's own
    /// job, built and dispatched through the same factory entry ([`Self::preview_typed_command_job`]).
    /// The one thing it does NOT share is the applying tail: the job runs to the completion it would
    /// publish, and nothing is published. It fails closed ([`agent_lane_carriage`]): a completion that publishes
    /// anything an agent transaction cannot carry is refused by name, never settled without it, and one that carries
    /// nothing but a notice or a selection is refused `app.command.no-effect`, its notices as structured causes.
    ///
    /// 🎟️ The admission it begins is consumed by the previewed job within this same call and retired
    /// through that job's own close protocol, so a prepared handle the caller never invokes leaves
    /// nothing behind.
    ///
    /// 🪟️ `"*"` is the catalog's own marker for an APP-scope verb — one that belongs to no
    /// particular window kind (`🗒️note` declares all 48 of its verbs this way). A concrete
    /// kind must own the verb; `"*"` addresses the app registry directly, exactly as
    /// `dispatch_action` does for every verb the shell sends.
    pub async fn preview_addressed_action(&mut self, invocation: &ManifestActionInvocation, meta: &ActionMeta, cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure> {
        if self.close_interrupted_agent_preview(cx)? { return Ok(None) }
        if self.host_events.resumes.in_flight(){return Ok(None)}
        let address=&invocation.address;
        let owner_app_id = self.app.instance_id().await;
        if address.app_id != owner_app_id {
            return Err((plugin_sdk_fault(format!("action app owner {} does not match {owner_app_id}", address.app_id))).into());
        }
        if address.window_instance_id.trim().is_empty() {
            return Err((plugin_sdk_fault("action window instance id must be non-empty")).into());
        }
        let reserved_kind = framework_reserved_action_kind(&address.action_id);
        if reserved_kind.is_none() && !self.tools.registry.has_mode(&address.mode_id).await {
            return Err((plugin_sdk_fault(format!("unknown action mode owner {}", address.mode_id))).into());
        }
        if reserved_kind.is_none() && !matches!(address.action_id.as_str(), "copy" | "cut" | "paste") && self.tools.registry.addressed_action(&address.window_kind_id, &address.action_id).await.is_none() {
            return Err(self.tools.registry.address_fault(&address.window_kind_id, &address.action_id).into());
        }
        let context = meta.view_state.as_deref().ok_or_else(|| plugin_sdk_fault("addressed action requires the caller's explicit language and terminology context"))?;
        semio_plugin_reactor_app::admit_addressed_action_view(context, &invocation.address)?;
        if matches!(address.action_id.as_str(), "copy" | "cut" | "paste") {
            return self.preview_clipboard(&address.action_id, DslValue::Object(invocation.arguments.iter().map(|(key, value)| (key.clone(), value.clone())).collect()), meta, cx).await;
        }
        let definition = self
            .tools.registry
            .get(&address.action_id)
            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.unknown-key"), format!("UI dispatch rejected unknown action key '{}' before command construction", address.action_id)))?;
        let kind = definition.kind;
        validate_ui_dispatch_classification("action", &address.action_id, definition.semantics.execution.interactive_job)?;
        if self.tools.agent_lane_preview.as_ref().is_none_or(|state|state.starting){
            if !self.admit_agent_lane_preview_key(meta,cx)?{return Ok(None)}
            if !self.original_typed_command.input_ready() {
                if !self.ingress.action_source_capture_ready(&address.action_id, cx){return Ok(None)}
                let mut original_args=if self.ingress.action_source_pending(){None}else{let mut arguments=invocation.arguments.clone();arguments.insert("windowId".into(),DslValue::String(address.window_instance_id.clone()));self.fill_agent_revisions(address,&mut arguments).await?;
                Some(DslValue::Object(arguments.into_iter().collect()))};
                let mut original_fault=None;
                let Some(slot)=self.ingress.stage_action_source(&address.action_id,&mut original_args,&mut original_fault,cx)?else{return Ok(None)};
                let Some(mut source)=self.ingress.action_ingress_sources.get_mut(slot).unwrap().loan_source(cx)?else{return Ok(None)};
                let prepared=self.prepare_original_action_source(&address.action_id,&mut source,cx).await;
                let terminal=!matches!(&prepared,Ok(false));
                self.ingress.action_ingress_sources.get_mut(slot).unwrap().return_source(std::mem::ManuallyDrop::into_inner(source),terminal);
                if terminal{self.ingress.pending_action_ingress_identity=None;}
                if !prepared?{return Ok(None)}
                return Ok(None);
            }
            self.begin_agent_lane_preview(meta, cx).await?;
            return Ok(None)
        }
        self.finish_agent_lane_preview(&address.action_id, kind, meta, cx).await
    }

    /// ⌨️ Previews the declared app or mode command through its original typed producer.
    pub async fn preview_addressed_command(&mut self, invocation: &semio_framework::manifest::CommandInvocation, meta: &ActionMeta, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {
        if self.close_interrupted_agent_preview(cx)? { return Ok(None) }
        if self.host_events.resumes.in_flight(){return Ok(None)}
        let address = &invocation.address;
        let command_id = address.command_id.as_str();
        let owner_app = self.app.instance_id().await;
        if let ManifestCommandOwnerAddress::Mode { mode_id, .. } = &address.owner {
            if meta.view_state.as_ref().and_then(|view| view.active_mode_id.as_deref()) != Some(mode_id.as_str()) {
                return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("plugin.unavailable"), "mode command requires its active retained caller surface context; activate that mode in the live shell before invocation").into());
            }
        }
        let definition = match &address.owner {
            ManifestCommandOwnerAddress::App { app_id, .. } if app_id == owner_app => self.tools.registry.app_command(command_id).await,
            ManifestCommandOwnerAddress::Mode { app_id, mode_id, .. } if app_id == owner_app && self.tools.registry.has_mode(mode_id).await => self.tools.registry.mode_command(mode_id, command_id).await,
            _ => return Err(plugin_sdk_fault("preview command does not belong to this app or one of its declared modes").into()),
        }.ok_or_else(|| plugin_sdk_fault(format!("preview command owner declares no command {command_id}")))?;
        let kind = definition.kind;
        validate_ui_dispatch_classification("command", command_id, definition.semantics.execution.interactive_job)?;
        if self.tools.agent_lane_preview.as_ref().is_none_or(|state| state.starting) {
            if !self.admit_agent_lane_preview_key(meta, cx)? { return Ok(None) }
            if !self.original_typed_command.input_ready() {
                if !self.ingress.action_source_capture_ready(command_id, cx) { return Ok(None) }
                let mut args = if self.ingress.action_source_pending() { None } else { Some(DslValue::Object(invocation.arguments.iter().map(|(key, value)| (key.clone(), value.clone())).collect())) };
                let mut fault = None;
                let Some(slot) = self.ingress.stage_action_source(command_id, &mut args, &mut fault, cx)? else { return Ok(None) };
                let Some(mut source) = self.ingress.action_ingress_sources.get_mut(slot).unwrap().loan_source(cx)? else { return Ok(None) };
                let prepared = self.prepare_original_action_source(command_id, &mut source, cx).await;
                let terminal = !matches!(&prepared, Ok(false));
                self.ingress.action_ingress_sources.get_mut(slot).unwrap().return_source(ManuallyDrop::into_inner(source), terminal);
                if terminal { self.ingress.pending_action_ingress_identity = None; }
                if !prepared? { return Ok(None) }
                return Ok(None);
            }
            self.begin_agent_lane_preview(meta, cx).await?;
            return Ok(None)
        }
        self.finish_agent_lane_preview(command_id, kind, meta, cx).await
    }

    /// 📋️ Previews one `copy`, `cut` or `paste` from the app's own clipboard hooks over the current document and selection:
    /// the copied fragment rides the result, the operations ride the transaction, and no clipboard is ever written.
    async fn preview_clipboard(&mut self, verb: &str, arguments: DslValue, meta: &ActionMeta, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {
        if let Some(fault) = X::reserved_action_refusal(&*self.time_travel, &*self.tool_runs, verb) { return Err(fault.into()); }
        if A::ROLE == AppRole::Viewer && viewer_rejects_action(verb) { return Err((viewer_read_only_fault(verb)).into()); }
        let maximum_bytes = self.tools.qualified_tool_proof(&*self.stores, verb)?.contract().max_output_bytes;
        self.as_render().refresh_cache().await?;
        let (snapshot, config, history) = self.history.command_cache_inputs();
        let interaction = self.interaction.interaction_state(&*self.stores).await;
        let operation = semio_plugin_decl_views::AppOperationContext { app_instance_id: meta.instance_id, parent_document_id: self.stores.store.envelope().id.clone(), operation_id: 0, generation: 0, canonical_base_revision: self.stores.store.content_revision(), retained: self.mounted_policy.maintenance, authoring_seed: self.stores.authoring_seed(&meta.actor) };
        let mut document = ArtifactView::with_operation(snapshot.as_ref(), history.as_ref(), operation);
        document.children = ChildContentView::clone(&self.child_composition.child_content_root);
        let locale = meta.view_state.as_ref().map(|view| view.locale);
        let emit = A::clipboard_emit(verb, Some(&arguments), &document, &semio_plugin_decl_views::ConfigView { snapshot: config.as_ref(), window: None }, &interaction, locale)?;
        if emit.effects.is_empty() && !emit.has_artifact_mutations() && emit.config_mutations.is_empty() && emit.child_preparations.is_empty() {
            return Err((agent_lane_no_effect_fault(verb, &emit.effects)).into());
        }
        self.publish_agent_lane_preview(verb, ActionKind::Clipboard, meta, emit, Default::default(), 0, maximum_bytes).await
    }

    /// 🧺️ Publishes only preview op bytes; the later transaction owns their application.
    async fn finish_agent_lane_preview(&mut self, action_id: &str, kind: semio_framework::ActionKind, meta: &ActionMeta, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {
        if self.original_typed_command.pending()&&self.original_typed_command.metadata.is_none()&&self.original_typed_command.operation.is_none(){cx.with_original_retirement(|cx|self.original_typed_command.close_step(cx))?;return Ok(None)}
        let maximum_bytes=self.tools.agent_lane_preview.as_ref().unwrap().maximum_bytes;
        let Some((emit,ephemeral,job_steps))=self.tools.advance_agent_lane_preview(action_id, cx)?else{return Ok(None)};
        self.publish_agent_lane_preview(action_id, kind, meta, emit, ephemeral, job_steps, maximum_bytes).await
    }

    /// 📤️ The result of one previewed emission: the op bytes a transaction carries, the held view lanes and every
    /// clipboard write as the result's own `clipboard` payload.
    async fn publish_agent_lane_preview(&mut self, action_id: &str, kind: semio_framework::ActionKind, meta: &ActionMeta, mut emit: Emit<A::Mutation, A::ConfigMutation, A::DraftMutation>, ephemeral: semio_plugin_decl_app::app_emission::EphemeralEmit<A>, job_steps: u64, maximum_bytes: usize) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {
        let clipboard = emit.effects.iter().rev().find_map(|effect| match effect {
            semio_framework::kernel::Effect::ClipboardWrite { fragment } => Some(semio_framework_value::ToValue::to_value(fragment)),
            _ => None,
        });
        let interaction_verbs = semio_plugin_interaction::interaction_topology::take_inline_interaction_verbs(&mut emit.effects);
        let publication = AgentLanePublication {
            carried_ops: emit.artifact_mutation_count() + emit.config_mutations.len() + emit.draft_mutations.len() + emit.child_emits.len(),
            document_ops: emit.artifact_mutation_count() + emit.child_emits.len() + emit.owned_child_emits.len(),
            effects: &emit.effects,
            window_config_ops: emit.window_config_mutations.len(),
            extension_calls: emit.extension_invocations.len(),
            events: emit.events.len(),
            selection_writes: emit.interaction_writes.len() + interaction_verbs.len(),
            tasks: emit.tasks.len(),
            presence: ephemeral.presence.len(),
            transient: ephemeral.transient.len(),
            window_transient: ephemeral.window_transient.len() + emit.ephemeral_writes.len(),
        };
        let replaces = publication.replaces_document();
        match agent_lane_carriage(&publication) {
            AgentLaneCarriage::Carried => {}
            AgentLaneCarriage::NoEffect => return Err((agent_lane_no_effect_fault(action_id, &emit.effects)).into()),
            AgentLaneCarriage::ViewOnly(lanes) => return Err((agent_lane_view_only_fault(action_id, &lanes.join(", "))).into()),
            AgentLaneCarriage::Uncarried(lanes) => return Err((agent_lane_uncarried_fault(action_id, &lanes.join(", "))).into()),
        }
        if A::ROLE == AppRole::Viewer && (replaces || emit.has_artifact_mutations() || !emit.child_emits.is_empty()) {
            return Err((viewer_read_only_fault(action_id)).into());
        }
        let mut artifact_op_bytes = Vec::with_capacity(emit.artifact_mutation_count());
        for op in emit.artifact_mutation_iter() {
            artifact_op_bytes.push(::protocol::OpBinary::encode_op(op).map_err(|error| error.into_fault())?);
        }
        for child in emit.child_emits.iter() {
            if !child.owner.is_empty() || self.child_composition.children.get(&(child.slot.clone(), child.child_id.clone())).is_none() {
                return Err((Fault::new(
                    FaultOrigin::Framework,
                    FaultCode::new("interactive-job.agent-lane-child-missing"),
                    format!("action '{}' edits owned child {:?} in slot {:?}, which this instance does not hold", action_id, child.child_id, child.slot),
                )).into());
            }
        }
        let child_op_bytes = ChildEmit::encode_groups(&emit.child_emits);
        let mut config_op_bytes = Vec::with_capacity(emit.config_mutations.len());
        for op in emit.config_mutations.iter() {
            config_op_bytes.push(::protocol::OpBinary::encode_op(op).map_err(|error| error.into_fault())?);
        }
        let mut draft_op_bytes = Vec::with_capacity(emit.draft_mutations.len());
        for op in emit.draft_mutations.iter() {
            draft_op_bytes.push(::protocol::OpBinary::encode_op(op).map_err(|error| error.into_fault())?);
        }
        let priced = artifact_op_bytes.iter().chain(config_op_bytes.iter()).chain(draft_op_bytes.iter()).map(Vec::len).sum::<usize>();
        if priced > maximum_bytes {
            return Err((Fault::new(
                FaultOrigin::Framework,
                FaultCode::new("interactive-job.preview-output"),
                format!("previewed action '{}' produced {priced} op byte(s); its exact output cap is {}", action_id, maximum_bytes),
            )).into());
        }
        let notices: Vec<DslValue> = emit.effects.iter().filter_map(|effect| match effect {
            semio_framework::kernel::Effect::Notify { message } => Some(DslValue::String(message.clone())),
            _ => None,
        }).collect();
        let replacement = match emit.effects.iter().find(|effect| replaces && matches!(effect, semio_framework::kernel::Effect::LoadDocument { .. })) {
            Some(semio_framework::kernel::Effect::LoadDocument { pack, spr }) => match self.child_composition.keep_load_effect(&*self.stores, semio_framework::kernel::Effect::LoadDocument { pack: pack.clone(), spr: spr.clone() }, action_id).await? {
                semio_framework::kernel::Effect::LoadDocument { pack, spr } => Some(DslValue::Object(vec![("pack".into(), DslValue::Bytes(pack)), ("spr".into(), DslValue::Bytes(spr))])),
                _ => return Err((plugin_sdk_fault("the identity stamp answered something other than a document load")).into()),
            },
            _ => None,
        };
        let selection_changes = emit.interaction_writes.len() + interaction_verbs.len();
        let held = semio_plugin_job::HeldViewLanes::<A> {
            ticket: self.tools.held_view_lane_ticket + 1,
            view_state: meta.view_state.clone(),
            window_config: std::mem::take(&mut emit.window_config_mutations),
            interaction_writes: std::mem::take(&mut emit.interaction_writes),
            interaction_verbs,
            presence: ephemeral.presence,
            transient: ephemeral.transient,
            window_transient: ephemeral.window_transient.into_iter().map(Into::into).chain(std::mem::take(&mut emit.ephemeral_writes)).collect(),
        };
        let holds = !(held.window_config.is_empty() && held.interaction_writes.is_empty() && held.interaction_verbs.is_empty() && held.presence.is_empty() && held.transient.is_empty() && held.window_transient.is_empty());
        let ticket = holds.then(|| {
            let ticket = held.ticket;
            self.tools.held_view_lane_ticket = ticket;
            self.tools.held_view_lanes.push_back(held);
            while self.tools.held_view_lanes.len() > semio_plugin_job::HELD_VIEW_LANES_MAXIMUM {
                self.tools.held_view_lanes.pop_front();
            }
            ticket
        });
        self.pending.last_emit_wire = Some(EmitWire { document: protocol::encode_ops_vec(&artifact_op_bytes), config: protocol::encode_ops_vec(&config_op_bytes), draft: protocol::encode_ops_vec(&draft_op_bytes), children: child_op_bytes });
        let mut result = ToolOperations::<A>::empty_result(action_id, meta, Vec::new(), Vec::new(), UiDirtyScope::None).await;
        result.output = DslValue::Object(vec![
            ("previewedAction".into(), DslValue::String(action_id.to_string())),
            ("actionKind".into(), DslValue::String(format!("{kind:?}"))),
            ("documentOps".into(), DslValue::String(artifact_op_bytes.len().to_string())),
            ("configOps".into(), DslValue::String(config_op_bytes.len().to_string())),
            ("draftOps".into(), DslValue::String(draft_op_bytes.len().to_string())),
            ("childGroups".into(), DslValue::String(emit.child_emits.len().to_string())),
            ("opBytes".into(), DslValue::String(priced.to_string())),
            ("jobSteps".into(), DslValue::String(job_steps.to_string())),
            ("notices".into(), DslValue::Array(notices)),
            ("selectionChanges".into(), DslValue::String(selection_changes.to_string())),
            ("heldViewLanes".into(), DslValue::String(ticket.unwrap_or_default().to_string())),
        ]);
        if let (DslValue::Object(fields), Some(replacement)) = (&mut result.output, replacement) {
            fields.push(("replacement".into(), replacement));
        }
        if let (DslValue::Object(fields), Some(clipboard)) = (&mut result.output, clipboard) {
            fields.push(("clipboard".into(), clipboard));
        }
        Ok(Some(result))
    }

    /// 👁️ Builds the SAME app-owned job the shell lane builds for this admitted command (`A::build_tool_job` over
    /// [`Self::capture_typed_command_roots`]), dispatches it through the SAME retained-wire factory entry
    /// `start_typed_command_operation` uses, and drives it through its own steps on this turn
    /// ([`drive_agent_lane_preview`]) to the completion it would publish — publishing nothing. Every job shape an
    /// app owns previews this way: the SDK's retained command, a plugin's own tool-command job (puzzle, writer, …)
    /// and a download job, whose file an agent transaction cannot carry and is refused by name. The run holds a
    /// keyed cancellation lease, so cancelling the document cancels the preview. Answers the emit, how many presence,
    /// transient and window-transient mutations the job's completion would publish (lanes an agent
    /// transaction cannot carry, see [`agent_lane_uncarried_lanes`]) and how many of the job's own steps ran.
    fn admit_agent_lane_preview_key(&mut self,meta:&ActionMeta,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if self.tools.agent_lane_preview.is_none(){
            let grant=cx.retained_grant();let bytes=size_of::<semio_plugin_job::AgentLanePreview<A>>();if cx.should_yield()||grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
            let Some(operation_id)=self.media.admit_typed_operation_slot(&*self.pending, &*self.tools)else{return Ok(false)};
            let revision=self.stores.store.content_revision_now();let key=ToolOperationKey{app_instance_id:meta.instance_id,document:ArtifactDocumentAuthority(meta.instance_id),operation_id,base_revision:semio_framework_job::RevisionId(u64::from_be_bytes(revision[..8].try_into().expect("revision lane width"))),generation:semio_framework_job::Generation(self.stores.store.generation_now())};
            let mut loan=None;cx.original_source_parent()?.admit_loan(&mut loan,cx)?;let Some(caller)=loan else{return Ok(false)};
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
            let config=semio_framework_job_worker_authority::BatchDriveConfig{retained:grant,site:"plugin_agent_lane_preview",stage:semio_framework_job::InteractiveStage::InteractiveStep,fuel_per_step:0,step_budget_us:0};
            self.tools.agent_lane_preview=Some(semio_plugin_job::AgentLanePreview{key:Some(key),caller:std::mem::ManuallyDrop::new(Some(caller)),starting:true,producer_request:None,producer_construction:Default::default(),producer_request_retirement:None,producer:None,children:None,completion:None,completion_close:None,lease:None,lease_close:None,config,maximum_bytes:0,steps:0,publication:None,complete:false,closing:false,publication_close:None});
        }
        let state=self.tools.agent_lane_preview.as_mut().unwrap();
        if state.closing{return Ok(false)}
        state.caller.as_ref().ok_or_else(||plugin_sdk_fault("original preview caller source is absent"))?.validate_context(cx)?;
        let key=state.key.as_ref().ok_or_else(||plugin_sdk_fault("original preview operation key is absent"))?;
        if key.app_instance_id!=meta.instance_id{return Err(plugin_sdk_fault("original preview operation belongs to another app instance").into())}
        if state.lease.is_none(){state.lease=self.tools.tool_cancellations.begin_keyed(key,cx)?;}
        Ok(state.lease.is_some())
    }

    async fn begin_agent_lane_preview(&mut self, meta: &ActionMeta, cx:&mut semio_framework_job::StepContext<'_>) -> Result<(),semio_framework_job::OriginalTurnFailure> {
        if !self.original_typed_command.input_ready() {
            return Err(plugin_sdk_fault("preview requires its original typed command and admission").into());
        }
        self.original_typed_command.validate(cx)?;
        let admission = self.original_typed_command.admission.as_ref().unwrap();
        self.media.require_complete_tool_operation_pipeline(admission)?;
        let verb = admission.verb.clone();
        let tool_key = admission.proof.key();
        let contract = admission.proof.contract();
        let payload_schema_id = admission.proof.schema_id();
        let decoded_items = admission.decoded_items;
        if self.original_typed_command.preview_context.is_some() {
            ArtifactOwnedContextHandle::stage_original_step(
                &mut self.original_typed_command.preview_context,
                &mut self.original_typed_command.preview_sealed_context,
                cx,
            )?;
            return Ok(());
        }
        let placement_bytes = size_of::<Option<ArtifactOwnedToolJobContext<A>>>() + size_of::<Option<[u64; 4]>>();
        if self.original_typed_command.preview_sealed_context.is_none()
            && (cx.should_yield() || cx.fuel_remaining() == 0
                || !cx.retained_work_can_enter(semio_framework_value::RetirementDemand { copy_bytes: placement_bytes, depth: 1, ..Default::default() }))
        {
            return Ok(());
        }
        for store in [0, 2, 3, 4] {
            if !self.ingest.snapshot_read_headroom(&mut *self.stores, &mut *self.interaction, store, cx)? {
                return Ok(());
            }
        }
        let (mut dispatch, source) = self.dispatch_with_original_typed_command();
        let roots = dispatch.capture_typed_command_roots(source.command.as_deref().unwrap(), meta).await?;
        let state = self.tools.agent_lane_preview.as_ref().ok_or_else(|| plugin_sdk_fault("original preview admission source is absent"))?;
        let key = state.key.as_ref().ok_or_else(|| plugin_sdk_fault("original preview operation key is absent"))?;
        if !state.starting || state.lease.is_none() || key.base_revision != roots.base_revision || key.generation != roots.generation {
            return Err(plugin_sdk_fault("original preview roots no longer match their admitted operation key").into());
        }
        let window_config = roots.window_config_authority.as_ref().map(|authority| &authority.snapshot);
        let window_transient = roots.window_transient_authority.as_ref().map(|authority| &authority.snapshot);
        let frontier = [roots.config_generation, roots.draft_generation, roots.presence_generation, roots.transient_generation];
        if let Some(context) = self.original_typed_command.preview_sealed_context.as_mut() {
            let identity = artifact_owned_tool_job_context_identity_digest(
                meta.instance_id, meta.view_state.as_deref(), roots.canonical_base_revision,
                roots.draft_generation, roots.transient_generation, roots.children.identity_digest(),
                (window_config, window_transient),
            );
            if self.original_typed_command.preview_frontier != Some(frontier)
                || context.identity_digest() != identity
                || context.window_config.as_ref().map(|window| window.authority()) != window_config.map(|window| window.authority())
            {
                return Err(plugin_sdk_fault("original preview roots changed before producer admission").into());
            }
            if !context.advance_admission(cx)? {
                return Ok(());
            }
        } else {
            let mut capture_grant = cx.retained_grant();
            if cx.should_yield() || cx.fuel_remaining() == 0 || capture_grant.maximum_items == 0
                || capture_grant.maximum_copy_bytes < placement_bytes || capture_grant.maximum_depth == 0
            {
                return Ok(());
            }
            capture_grant.maximum_items -= 1;
            capture_grant.maximum_copy_bytes -= placement_bytes;
            let window_config = window_config.map(|snapshot| snapshot.try_duplicate()).transpose().map_err(FaultFrom::into_fault)?;
            let window_transient = window_transient.map(|snapshot| snapshot.try_duplicate()).transpose().map_err(FaultFrom::into_fault)?;
            let presence_local = self.stores.presence_store.local_read().map_err(Fault::from)?;
            let capture_fuel = cx.fuel_remaining() - 1;
            let deadline = cx.original_absolute_deadline_us();
            let window_id = meta.view_state.as_deref().and_then(|view| view.window_id.as_deref());
            let child_generation = self.child_composition.child_content_generation;
            let expects_tool_run = self.tool_runs.original_view_for(window_id, child_generation).is_some();
            let mut tool_run = None;
            let captured = cx.with_original_work_loan(capture_fuel, deadline, |cx| {
                cx.with_retained_loan(capture_grant, |cx| {
                    tool_run = self.tool_runs.capture_original_view_for(window_id, child_generation, cx)?;
                    Ok(())
                })
            });
            if tool_run.is_none() && (expects_tool_run || captured.is_err()) {
                return captured;
            }
            let context = ArtifactOwnedToolJobContext::new(
                meta.instance_id, meta.view_state.clone(), roots.canonical_base_revision,
                roots.draft_generation, roots.transient_generation,
                ArtifactOwnedToolJobSnapshots {
                    children: roots.children, draft: roots.draft_snapshot, transient: roots.transient,
                    window_config, window_transient,
                },
            )
            .with_source_issuers(&self.stores.draft_store, &self.stores.transient_store)
            .with_presence(presence_local, roots.presence_peers, self.stores.presence_store.peer_retirement_factory())
            .with_original_tool_run(tool_run)
            .with_provisional(self.tool_machines.provisional_values(), self.tool_machines.provisional_generation());
            *self.original_typed_command.preview_context = Some(context);
            self.original_typed_command.preview_frontier = Some(frontier);
            let receipt = cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: placement_bytes, ..Default::default() });
            cx.consume_fuel(1);
            captured?;
            receipt?;
            return Ok(());
        }

        let handoff_bytes = self.original_typed_command.preview_handoff_copy_bytes()
            + size_of::<Option<ArtifactOwnedToolJobRequest<A>>>()
            + size_of::<Option<ArtifactToolCompletion<A>>>()
            + size_of::<semio_framework_job_worker_authority::BatchDriveConfig>()
            + size_of::<(usize, bool)>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() == 0
            || !cx.retained_work_can_enter(semio_framework_value::RetirementDemand { copy_bytes: handoff_bytes, depth: 1, ..Default::default() })
        {
            return Ok(());
        }
        let seed_handle = artifact_handle_of(&format!("{}/{}/{verb}/{}", meta.instance_id, self.tools.tool_controller_id(), roots.base_revision.0)).await;
        let operation = semio_framework_job::Operation::new(key.operation_id, roots.base_revision, roots.generation, (seed_handle.0 as u64) ^ ((seed_handle.0 >> 64) as u64));
        let completion = ArtifactToolCompletion::<A>::new();
        let snapshot_read = self.stores.store.snapshot_read().map_err(FaultFrom::into_fault)?;
        let window_config = window_config.map(|snapshot| snapshot.try_duplicate()).transpose().map_err(FaultFrom::into_fault)?;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: handoff_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        let (command, raw_wire) = self.original_typed_command.take_preview_input();
        let context = self.original_typed_command.preview_sealed_context.take().expect("preview keeps its sealed context until request handoff");
        let request = ArtifactOwnedToolJobRequest::new(ArtifactOwnedToolJobInputs {
            picker_custody:false,
            source_binding: semio_framework::action_bus::OriginalToolSourceBinding::borrow(cx),
                retained:self.mounted_policy.maintenance,
            command: semio_plugin_decl_app::tool_contract::ArtifactOriginalToolCommand::from_admitted_op_binary(command,&raw_wire,semio_framework::action_bus::OriginalToolSourceBinding::borrow(cx)),
            input: Some(raw_wire),
            checkpoint: None,
            operation,
            controller_id: tool_key.controller_id,
            tool_id: tool_key.tool_id,
            payload_schema_id,
            contract,
            decoded_items,
            app_instance_id: meta.instance_id,
            parent_document_id: self.stores.store.envelope().id.clone(),
            canonical_base_revision: roots.canonical_base_revision,
            authoring_seed: self.stores.authoring_seed(&meta.actor),
            snapshot: roots.snapshot,
            snapshot_read,
            config: roots.config,
            window_config,
            history: roots.history,
            interaction_state: roots.interaction_state,
            interaction_hover: std::sync::Arc::new(roots.interaction_hover),
            context,
            instance_operation_owner: self.tools.instance_operation_owner.clone(),
            output_chunks: ArtifactOutputChunks::new(contract.max_output_bytes),
            completion: completion.clone(),
        });
        let config=semio_framework_job_worker_authority::BatchDriveConfig{retained:grant,site:"plugin_agent_lane_preview",stage:semio_framework_job::InteractiveStage::InteractiveStep,fuel_per_step:contract.max_work_units_per_step,step_budget_us:u64::from(contract.max_step_micros)};
        let state=self.tools.agent_lane_preview.as_mut().expect("original preview lease remains received");state.producer_request=Some(request);state.completion=Some(completion);state.config=config;state.maximum_bytes=contract.max_output_bytes;state.starting=false;
        Ok(())
    }

    fn close_interrupted_agent_preview(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(state) = self.tools.agent_lane_preview.as_ref() else { return Ok(false) };
        let entering_close = !state.closing && cx.is_cancelled();
        if !state.closing && !entering_close {
            return Ok(false);
        }
        cx.with_original_retirement(|cx| {
            if entering_close {
                let copy_bytes = size_of::<(bool, bool)>();
                if cx.retirement_should_yield()
                    || cx.fuel_remaining() == 0
                    || !cx.retained_work_can_enter(semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
                {
                    return Ok(true);
                }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })?;
                cx.consume_fuel(1);
                self.tools.agent_lane_preview.as_mut().expect("preview cancellation owns its admitted lane").closing = true;
                self.original_typed_command.abandon();
                return Ok(true);
            }
            if self.original_typed_command.pending() {
                self.original_typed_command.close_step(cx)?;
            } else {
                let grant = cx.retained_grant();
                self.tools.close_agent_lane_preview(cx, grant)?;
            }
            Ok(true)
        })
    }

    /// 📨️ Both declared invocation types preview their genuine producer without applying its operations.
    pub async fn dispatch_command_frame(&mut self, command_bytes: &[u8], meta: &ActionMeta, _identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>,semio_framework_job::OriginalTurnFailure> {
        let request: semio_framework::kernel::PureCommandRequest = semio_plugin_plugin_program::decode_wire_serialized::<semio_framework::kernel::PureCommandRequest>(command_bytes).await.map_err(|_| {
            Fault::new(
                FaultOrigin::Framework,
                FaultCode::new("interactive-job.missing-exact-key"),
                "pure command bytes require one schema-owned PureCommandRequest with a declared invocation and optional explicit caller context",
            )
        })?.bind_context(meta.view_state.as_deref())?;
        let meta = ActionMeta { actor: meta.actor.clone(), instance_id: meta.instance_id, view_state: request.view_state.map(std::sync::Arc::new), expected_document_revision: meta.expected_document_revision };
        if cx.is_cancelled() && self.close_interrupted_agent_preview(cx)? {
            return Ok(None);
        }
        let outcome = match self.original_typed_command.refused_turn(cx) {
            Some(turn) => turn,
            None => {
                let turn = match request.invocation {
                    semio_framework::kernel::PureInvocation::Command(invocation) => self.preview_addressed_command(&invocation, &meta, cx).await,
                    semio_framework::kernel::PureInvocation::Action(invocation) => self.preview_addressed_action(&invocation, &meta, cx).await,
                };
                if turn.is_err() {
                    if let Some(state) = self.tools.agent_lane_preview.as_mut() {
                        state.closing = true;
                    }
                }
                self.original_typed_command.settle_refusal(turn)
            }
        };
        if outcome.is_err() {
            if let Some(state) = self.tools.agent_lane_preview.as_mut() { state.closing = true; }
        }
        outcome
    }
}

#[cfg(test)]
mod retained_action_tests {
    use super::retained_action_v1;

    #[test]
    fn retained_action_survives_equal_distinct_turn_inputs() {
        for row in include_str!("retained-action.fixture").lines() {
            let fields: Vec<_> = row.split('|').collect();
            let retained = Some(fields[0].to_owned());
            let first = fields[1].to_owned();
            let second = fields[1].to_owned();
            assert_ne!(first.as_ptr(), second.as_ptr());
            let a = retained_action_v1(&first, &retained);
            let b = retained_action_v1(&second, &retained);
            assert_eq!(a.is_some(), fields[2] == "true");
            assert_eq!(b.is_some(), fields[2] == "true");
            if let (Some(a), Some(b)) = (a, b) {
                assert_eq!(a.as_ptr(), retained.as_ref().unwrap().as_ptr());
                assert_eq!(a.as_ptr(), b.as_ptr());
            }
        }
        assert!(retained_action_v1("setGridVisible", &None).is_none());
    }
}
