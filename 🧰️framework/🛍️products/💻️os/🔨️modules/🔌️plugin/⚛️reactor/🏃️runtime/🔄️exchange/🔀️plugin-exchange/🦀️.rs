//! 🔀️ The plugin exchange dispatcher: one function over every command, action and operation.

struct ArchiveAbandon<PA: semio_plugin_reactor_app::PluginApp>{cell:std::sync::Arc<semio_plugin_reactor_lifecycle::life_app_cell::RuntimeAppCell<PA>>,operation:u64,admitted:bool}
impl<PA: semio_plugin_reactor_app::PluginApp> semio_plugin_reactor_app::OriginalArchiveAbandon for ArchiveAbandon<PA>{
 fn set_admitted(&mut self,admitted:bool){self.admitted=admitted}
 fn is_admitted(&self)->bool{self.admitted}
 fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{if !self.admitted{return Ok(true)}let Some(mut instance)=self.cell.host_instance()else{return Ok(false)};instance.app.retire_abandoned_document_archive_load(self.operation,cx)}
 fn release_demand(&self)->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{release_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()}}
}

use semio_plugin_decl_emission::ActionMeta;
use semio_plugin_decl_app::{ArtifactApp, EphemeralSnapshot};
use semio_plugin_decl_media::ArtifactMediaExportPoll;
use semio_plugin_runtime_ops::ops_ingress::{COMMAND_INGRESS_MOVES_PER_TURN, PluginCommandIngress, PluginCommandIngressStep, PluginExchangeOutput, encode_exchange_frames, push_invocation_side_frames, relay_clear_default_app, relay_open_artifact, relay_set_default_app, transaction_proposal_frame};
use semio_plugin_runtime_ops::ops_surface_render::{ContextMenuWireRequest, answer_context_menu};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_plugin_job::EmitWire;
use semio_plugin_extension::extension_runtime_lift::extension_retirement::ExtensionResourceOwner;
use semio_framework::{Fault, FaultCode, FaultFrom, FaultOrigin};
use semio_plugin_plugin_program::{Plugin, PluginProgram, decode_wire_serialized, encode_wire_serialized};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime;
use semio_plugin_runtime_ops::ops_typed_operations::{TYPED_OPERATION_REPLY_LEFTOVER_PUMPS, advance_typed_operation_output, advance_typed_operation_output_with_leftover, drive_self_waking_ready, media_export_handle_from_wire, media_export_handle_into_wire, merge_typed_operation_leftover_into_reply};
use semio_plugin_window_config::WindowConfigPack;
use semio_plugin_reactor_app::app_runtime_helpers::{debug_runtime_line, plugin_internal_fault};
use semio_plugin_runtime_instances::inst_wire_frames::{decode_wire_serialized_or, instance_actor, push_app_fault, push_dispatch_fault, push_os_fault, read_conflicts_frames, resolve_conflict_frames, set_merge_policy_frames, with_instances_mut, with_instances_original_mut};
use semio_plugin_runtime_ops::ops_wire_limits::find_instance;
use semio_plugin_runtime_ops::ops_media::{MediaImport, plugin_cancel_media_export, plugin_consume_media, plugin_poll_media_export, plugin_produce_media, plugin_retain_media_export_result, plugin_submit_media_export, plugin_take_media_export_chunk};
use semio_plugin_runtime_ops::ops_document::{plugin_document_pack, plugin_ingest_operations};

#[path = "🎯️document-and-child-commands/🦀️.rs"]
mod document_and_child_commands;
use document_and_child_commands::{arm_local_interaction_query, arm_context_menu, arm_apply_envelopes, arm_load_children, arm_read_children, arm_read_child_heads, arm_read_history};

#[path = "📦️document-archive-commands/🦀️.rs"]
mod document_archive_commands;
use document_archive_commands::{arm_load_document_archive, arm_merge_document_archive, arm_poll_document_archive_load, arm_cancel_document_archive_load, arm_acknowledge_document_archive_load, arm_read_document_identity, arm_read_document_archive};

#[path = "📸️projection-commands/🦀️.rs"]
mod projection_commands;
use projection_commands::{arm_begin_projection_capture, arm_poll_projection_capture, arm_read_projection_capture_page, arm_close_projection_capture};

#[path = "⚙️config-commands/🦀️.rs"]
mod config_commands;
use config_commands::{arm_load_config, arm_read_config, arm_read_draft, arm_read_state, arm_load_window_config, arm_read_window_configs};

#[path = "🎞️media-commands/🦀️.rs"]
mod media_commands;
use media_commands::{arm_media_in, arm_submit_media_export, arm_poll_media_export, arm_cancel_media_export, arm_media_fingerprint};

#[path = "🔁️transaction-commands/🦀️.rs"]
mod transaction_commands;
use transaction_commands::{arm_transaction_prepare, arm_transaction_publication, arm_transaction_rollback};

#[path = "🌐️relay-and-conflict-commands/🦀️.rs"]
mod relay_and_conflict_commands;
use relay_and_conflict_commands::{arm_open_artifact, arm_set_default_app, arm_clear_default_app, arm_set_merge_policy, arm_resolve_conflict, arm_read_conflicts};

#[path = "🏁️exchange-finish/🦀️.rs"]
mod exchange_finish;
use exchange_finish::finish_exchange;

/// 🧾️ The two facts the command arms of one exchange record for its tail: whether the document mutated and which typed operation the command started.
#[derive(Default)]
struct ExchangeFlags {
    mutated: bool,
    started_typed_operation: Option<u64>,
}

/// 🪜️ Moves of one retained `MediaIn` custody (descriptor parse, typed receiving and its retirement, payload donation, metadata, reserved preparation, import) one turn may chain while each move still spends fuel or moves retained stock and the turn has not yielded; the typed receive runs as many receiving actions per move as its scope slice admits (ticket 26/11/22 GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END, `📨️media-in-receive.md`).
const MEDIA_IN_MOVES_PER_TURN: usize = 1_024;

/// 🕹️ The typed operation an `AppCommand::Command` of this exchange STARTED (its reply's
/// `output.operationId`) — the operation whose inline interaction fold this exchange still
/// tries to land before the reply is sealed (`TYPED_OPERATION_REPLY_LEFTOVER_PUMPS`).
///
/// 🧮️ B1: `command` is a binary-encoded `store::os_store::store_schema::ArtifactCommand<A::ConfigMutation>` —
/// real dispatch against the config store (replaces the deleted `apply_config_bytes`
/// whole-record-replace legacy path); undo/redo/checkpoint all work on config now.
///
/// 🔀️ Contract §5.1: a gesture whose mutations carried foreign steps
/// applied nothing (`dispatch_emit` stashed a proposal instead) — frame
/// `AppFrame::TransactionProposal` in place of the ordinary
/// `Invocation` frame whenever one is pending.
///
/// 🚧️ Wave 1 stub — see this function's doc comment.
///
/// 🗂️ Decodes straight into the typed wire shape and encodes the typed response straight
/// back out — no intermediate `Value`/JSON-string hop through `plugin_context_menu`
/// (which stays as the separate string-in/string-out entry point the WIT boundary needs).
///
/// 🔀️ Same proposal check as `AppCommand::Command` above — the six
/// history verbs never carry foreign steps in practice, but
/// `dispatch_emit` is the shared choke point, so this arm is covered too.
///
/// ⚔️ Pushed unsolicited after every ingest, next to `DocumentChanged`
/// (contract §C8): one `MergeReport` per ingested envelope, then the
/// authoritative open-conflict projection once the whole batch has landed.
///
/// 🧸️ Composed children are their own envelopes with their own histories, so they
/// need their own load/read pair — a parent's own pack+spr (`AppFrame::Document`) carries none
/// of them, and before this existed a genesis child lived only until the process
/// ended.
///
/// 🌉️ `with_instances_mut`'s callback is deliberately sync (single-threaded
/// `RefCell::borrow_mut` reentrancy guard, see its own doc comment) —
/// bridged via `resolve_ready` exactly like `media_fingerprint` above.
///
/// 🧮️ B1: real work — loads straight into the config `ArtifactStore` (was routed
/// through the deleted `apply_config_bytes` whole-record-replace legacy path).
///
/// 🧮️ B1: real work — the config store's current pack+spr+ops (was a stub always
/// returning empty bytes).
///
/// 🔀️ Member state machine (contract §5.3-§5.10) — see `📓️w1-b-report.md` for the
/// full frame/rejection-code table.
///
/// 🕹️ Ticket 26/09/16/INPUT-CAUSALITY-LEDGER §2 C — the operation this command started owes
/// its inline interaction fold's leftover `InteractionView` to THIS reply (`output` is the only
/// lane `applyLeftoverInteractionView` reads for a typed command), so the ladder is driven a
/// few more bounded units here — exactly the units the reactor's own continuation would drive
/// next — until that fold lands, a result page is presented (the host must ACK it first),
/// nothing is runnable, or the bound is spent. A fold that lands later still rides the `Ui`
/// progress frame's `output`.
///
/// 🌉️ Rewritten from a `.map(protocol::encode_app_frame).collect()` into an explicit loop
/// (sync — `Iterator::map` cannot take an async closure, and `encode_app_frame` is genuinely async).
pub async fn plugin_exchange<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance_id: u32, command: &mut Option<(u64, PluginCommandIngress)>, state:&mut semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginExchangeOutput, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};
    debug_runtime_line(format_args!("[TRACE] plugin_exchange entry instance={instance_id} command={}", command.is_some()));
    let constructing = with_instances_mut(runtime, |list| { let instance = find_instance(list, instance_id)?; Ok(instance.app.store_constructor_is_pending()) }).await?;
    if constructing {
        let mut output = with_instances_original_mut(runtime, |list| { let mut instance = find_instance(list, instance_id)?; let cell=instance.cell;let mut pages=match cell.result_pages.try_lock(){Ok(pages)=>pages,Err(std::sync::TryLockError::WouldBlock)=>{cx.note_silent_gate("exchange#result-pages-busy",None);return Ok(PluginExchangeOutput::default())},Err(std::sync::TryLockError::Poisoned(_))=>return Err(plugin_internal_fault("original result receiving authority is poisoned").into())}; advance_typed_operation_output(&mut instance.app, instance_id, &mut pages, identity,cx) }).await?;
        return Ok(output);
    }
    if state.applied && command.is_some() { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"an applied command exchange never runs again: its caller retires the decoded command").into()); }
    let mut frames=&mut state.frames;
    let mut effect_bytes=&mut state.effects;
    let mut event_bytes=&mut state.events;
    let mut command_terminal_fault = None;
    let presence_pending = None;
    let mut presence_terminal = None;
    let mut presence_terminal_fault = None;
    let mut flags = ExchangeFlags::default();
    if let Some((seq,ingress))=command.take(){match ingress.advance_original(COMMAND_INGRESS_MOVES_PER_TURN,cx){
        PluginCommandIngressStep::Refused{owner,failure}=>{*command=Some((seq,owner));return Err(failure.into())},
        PluginCommandIngressStep::Pending(ingress)=>{*command=Some((seq,ingress));cx.note_silent_gate("exchange#command-ingress-pending",None);return Ok(PluginExchangeOutput::default())},
        PluginCommandIngressStep::Ready(owner)=>*command=Some((seq,PluginCommandIngress::Decoded(owner))),
        PluginCommandIngressStep::TerminalOriginalFailure(failure)=>return Err(failure.into()),
        PluginCommandIngressStep::Closed=>return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"retired command cannot enter semantic dispatch").into()),
        PluginCommandIngressStep::TerminalFault(fault)=>{command_terminal_fault=Some(semio_framework_diagnostic::encode_fault_bytes(&fault));push_app_fault(frames,Some(seq),fault).await;return Ok(PluginExchangeOutput{frames:encode_exchange_frames(frames).await,effects:std::mem::take(effect_bytes),events:std::mem::take(event_bytes),command_terminal_fault,..Default::default()})}
    }}
    let presence_outcome = with_instances_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        Ok(instance.app.take_presence_outcome())
    })
    .await;
    let presence_outcome=presence_outcome?;
    if let Some(outcome) = presence_outcome {
        presence_terminal = Some(outcome.seq);
        match outcome.fault {
            Some(fault) => {
                presence_terminal_fault = Some(semio_framework_diagnostic::encode_fault_bytes(&fault));
                push_app_fault(&mut frames, Some(outcome.seq), fault).await;
            }
            None => frames.push(protocol::AppFrame::Done { in_reply_to: outcome.seq }),
        }
    }
    if let Some((envelope_seq,PluginCommandIngress::Decoded(owner)))=command.as_mut(){let envelope_seq=*envelope_seq;
        let manifest_result=if let Some(manifest_seq)=owner.command_seq{
            let mounted_origin=state.mounted_origin.and_then(|origin|origin.action_origin(instance_id,envelope_seq,manifest_seq));
            match owner.advance_manifest_step(runtime,instance_id,state.commit_witness,state.window_selection,state.picker_custody,mounted_origin,identity,cx).await{
                Ok(Some(result))=>Some(result),
                result=>{let refused=match(result,owner.receiving.as_mut()){(Err(failure),Some(receiving))=>receiving.settle_refused_dispatch(failure),(Err(failure),None)=>Some(failure),_=>None};if let Some(failure)=refused{let identity=owner.receiving.as_ref().map_or((cx.operation(),cx.generation()),|owner|owner.identity());retain_decoded_exchange_failure(command,Some(failure),identity,None);}cx.note_silent_gate("exchange#manifest-step-pending",None);return Ok(PluginExchangeOutput::default())}
            }
        }else{None};
        if let Some(result)=manifest_result{state.manifest=Some(result)}
        if let Some((seq,Err(fault)))=state.manifest.as_ref(){let seq=*seq;push_app_fault(&mut frames,Some(seq),fault.clone()).await;}else if let Some((seq,Ok(result)))=state.manifest.as_ref(){let seq=*seq;
                        let (proposal, report) = with_instances_mut(runtime, |list| {
                            let mut instance = find_instance(list, instance_id)?;
                            Ok((::semio_framework_async::poll::resolve_ready(instance.app.take_pending_transaction_proposal()), ::semio_framework_async::poll::resolve_ready(instance.app.dispatch_report()).clone()))
                        })
                        .await?;
                        if let Some(proposal) = proposal {
                            frames.push(transaction_proposal_frame(instance_id, seq, proposal).await);
                            push_invocation_side_frames(&mut effect_bytes, &mut event_bytes, &result).await;
                        } else {
                            let output = encode_wire_serialized(&result.output);
                            let diagnostics = encode_wire_serialized(&result.diagnostics);
                            let mutations = encode_wire_serialized(&result.mutations);
                            let inverse_group = encode_wire_serialized(&result.inverse_group);
                            if mutations.len() > ::replication::wire::command_ingress::INVOCATION_RESULT_PACK_MAXIMUM_BYTES || inverse_group.len() > ::replication::wire::command_ingress::INVOCATION_RESULT_PACK_MAXIMUM_BYTES {
                                push_dispatch_fault(&mut frames, seq, Fault::new(FaultOrigin::Plugin, FaultCode::new("plugin.invocation-result-capacity"), "packed mutations or inverse group exceed command transport authority"), &report).await;
                            } else {
                                flags.mutated = true;
                                flags.started_typed_operation = result.output.get("operationId").and_then(DslValue::as_str).and_then(|operation| operation.parse::<u64>().ok());
                                frames.push(protocol::AppFrame::Invocation {
                                    in_reply_to: seq,
                                    output,
                                    diagnostics,
                                    ui_scope: encode_wire_serialized(&result.ui_scope),
                                    history_patch: encode_wire_serialized(&result.history_patch),
                                    messages: encode_wire_serialized(&report),
                                    mutations,
                                    inverse_group,
                                });
                                push_invocation_side_frames(&mut effect_bytes, &mut event_bytes, &result).await;
                            }
                        }
        }else{
        let mut original_media_submission_ready=false;
        let mut original_media_poll_ready=false;
        let mut original_media_failure:Option<semio_framework_job::OriginalTurnFailure>=None;
        let mut original_media_domain=None;
        let mut advance_media_operation = false;
        let media_pending=match owner.original_command(){
            Some(protocol::AppCommand::MediaIn { .. }) => {
                let receiving = async {
                    for _ in 0..MEDIA_IN_MOVES_PER_TURN {
                        let before = (cx.retained_progress(), cx.fuel_remaining());
                        let step: Result<bool, semio_framework_job::OriginalTurnFailure> = async {
                            if owner.original_media_finished() {
                                return owner.settle_original_media_import(cx).map(|ready| !ready);
                            }
                            if !owner.prepare_media_descriptor(cx)? {
                                return Ok(true);
                            }
                            let accepted = if let Some((port, schema, media_type)) = owner.structured_media_binding() {
                                with_instances_original_mut(runtime, |list| {
                                    let instance = find_instance(list, instance_id)?;
                                    Ok(instance.app.accepts_original_structured_media(port, schema, media_type))
                                }).await?
                            } else if let Some((port, format)) = owner.natural_file_binding() {
                                let media_type = with_instances_original_mut(runtime, |list| {
                                    let instance = find_instance(list, instance_id)?;
                                    Ok(instance.app.original_natural_file_media_type(port, format))
                                }).await?;
                                if let Some(media_type) = media_type {
                                    owner.bind_natural_file_media_type(media_type);
                                }
                                media_type.is_some()
                            } else {
                                false
                            };
                            if !owner.media_is_intrinsic() && !owner.media_original_started() && !accepted {
                                let ready = with_instances_original_mut(runtime, |list| {
                                    let mut instance = find_instance(list, instance_id)?;
                                    ::semio_framework_async::poll::resolve_ready(instance.app.prepare_media_import(cx)).map_err(Into::into)
                                }).await?;
                                return if ready { owner.take_media_in(cx, &mut state.media_input).map(|ready| !ready) } else { Ok(true) };
                            }
                            if !owner.prepare_media_payload(accepted, cx)? {
                                return Ok(true);
                            }
                            if !owner.prepare_media_metadata(runtime, instance_id, cx)? {
                                return Ok(true);
                            }
                            let natural_file = owner.natural_file_binding().is_some();
                            let archive_selected = {
                                let (port, media, _, progress) = owner.media_import_parts()?;
                                if progress.archive_producer.is_some() || state.media_archive.is_some() { true } else if natural_file && media.is_some() {
                                    let media = media.as_ref().expect("natural-file media remains resident");
                                    with_instances_original_mut(runtime, |list| {
                                        let instance = find_instance(list, instance_id)?;
                                        Ok(instance.app.prepares_original_media_archive(port, media))
                                    }).await?
                                } else { false }
                            };
                            if archive_selected {
                                if state.media_archive.is_none() {
                                    let (port, media, _, progress) = owner.media_import_parts()?;
                                    let media = media.as_ref().ok_or_else(|| semio_framework_value::ValueError::invariant("archive producer lost its original media"))?;
                                    if progress.archive_producer.is_none() {
                                        let admitted = with_instances_original_mut(runtime, |list| {
                                            let mut instance = find_instance(list, instance_id)?;
                                            instance.app.begin_original_media_archive(port, media, &mut progress.archive_producer, cx).map_err(Into::into)
                                        }).await?;
                                        if admitted != progress.archive_producer.is_some() { return Err(semio_framework_value::ValueError::invariant("archive producer admission must donate its exact owner only on completion").into()); }
                                        return Ok(true);
                                    }
                                    let producer = progress.archive_producer.as_mut().expect("funded producer is retained");
                                    let grant = cx.retained_grant();
                                    let bytes = std::mem::size_of::<Option<(u64,u64)>>();
                                    if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < 2 || grant.maximum_items < 2 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(true); }
                                    let current = cx.retained_progress();
                                    current.checked_add(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                                    let loan = semio_framework_value::RetainedCloneGrant { maximum_items: (grant.maximum_items - 1).min(usize::MAX - current.copied_items - 1), maximum_copy_bytes: (grant.maximum_copy_bytes - bytes).min(usize::MAX - current.copied_bytes - bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.min(usize::MAX - current.retained_capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.min(usize::MAX - current.released_bytes), ..grant };
                                    cx.consume_fuel(1);
                                    let (ready,witness) = cx.with_retained_loan(loan, |cx| ::semio_framework_async::poll::resolve_ready(with_instances_original_mut(runtime, |list| {
                                        let mut instance = find_instance(list, instance_id)?;
                                        let witness = instance.app.document_witness_state().ok_or_else(|| semio_framework_value::ValueError::invariant("archive producer lost its mounted document witness"))?;
                                        let ready = instance.app.advance_original_media_archive(port, media, producer.as_mut(), &mut state.media_archive, cx)?;
                                        if instance.app.document_witness_state() != Some(witness) { return Err(semio_framework_value::ValueError::invariant("archive target changed during production").into()); }
                                        Ok((ready,witness))
                                    })).map_err(Into::into))?;
                                    if ready != state.media_archive.is_some() { return Err(semio_framework_value::ValueError::invariant("archive producer must donate exactly one complete result").into()); }
                                    if ready { progress.archive_witness=Some(witness);cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?; }
                                    return Ok(true);
                                }
                                if !cx.with_original_retirement(|cx|owner.close_original_media_archive_producer(cx))? { return Ok(true); }
                                if !owner.close_original_media_source(cx)? { return Ok(true); }
                                let seq = match owner.original_command() { Some(protocol::AppCommand::MediaIn { seq, .. }) => *seq, _ => return Err(semio_framework_value::ValueError::invariant("archive source lost its command").into()) };
                                if !owner.admit_archive_abandon(
                                    std::mem::size_of::<ArchiveAbandon<PA>>(),
                                    || {
                                        let registry = runtime.instances.try_borrow()
                                            .map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
                                        let cell = std::cell::Ref::filter_map(registry, |registry| registry.get(instance_id))
                                            .map_err(|_| plugin_internal_fault(format!("unknown instance: {instance_id}")))?;
                                        Ok(move || Box::new(ArchiveAbandon {
                                            cell: std::sync::Arc::clone(&cell),
                                            operation: seq,
                                            admitted: false,
                                        }) as Box<dyn semio_plugin_reactor_app::OriginalArchiveAbandon>)
                                    },
                                    cx,
                                )? {
                                    return Ok(true);
                                }
                                let (_, _, _, progress) = owner.media_import_parts()?;
                                let paid = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<bool>(), ..Default::default() };
                                if cx.should_yield() || cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth == 0 || !paid.fits(cx.retained_grant()) { return Ok(true); }
                                cx.retained_progress().checked_add(paid)?;
                                progress.complete = true;
                                cx.consume_retained(paid)?;
                                cx.consume_fuel(1);
                                return Ok(true);
                            }
                            let (port, media, meta, progress) = owner.media_import_parts()?;
                            let complete = with_instances_original_mut(runtime, |list| {
                                let mut instance = find_instance(list, instance_id)?;
                                ::semio_framework_async::poll::resolve_ready(instance.app.advance_original_media_import(port, media, meta, progress, cx)).map_err(Into::into)
                            }).await?;
                            advance_media_operation = owner.original_media_mounted() && !complete;
                            Ok(true)
                        }.await;
                        match step {
                            Ok(true) if !cx.should_yield() && (cx.retained_progress(), cx.fuel_remaining()) != before => continue,
                            other => return other,
                        }
                    }
                    Ok(true)
                }.await;
                match receiving {
                    Ok(pending) => pending,
                    Err(failure) => {
                        original_media_failure = Some(failure);
                        true
                    }
                }
            },
            Some(protocol::AppCommand::SubmitMediaExport{..})=>{
                let(port,parent,revision,checkpoint,receiver)=owner.media_submission_parts()?;
                let submitted=match semio_framework_job::injected_fault(semio_framework_job::InjectionSite::Media,port){Some(fault)=>Err(fault.into()),None=>plugin_submit_media_export(runtime,instance_id,port,parent,revision,checkpoint,receiver,cx).await};
                match submitted{Ok(ready)=>original_media_submission_ready=ready,Err(failure)=>original_media_failure=Some(failure.into())};
                !original_media_submission_ready
            },
            Some(protocol::AppCommand::PollMediaExport{..})=>{
                let(loan,poll,status)=owner.media_poll_parts()?;
                if poll.is_none()&&status.is_none(){match plugin_poll_media_export(runtime,instance_id,loan,poll,cx).await{Ok(ready)=>original_media_poll_ready=ready,Err(failure)=>original_media_failure=Some(failure)}}else{original_media_poll_ready=true}
                if original_media_failure.is_none()&&original_media_poll_ready&&(status.is_some()||matches!(poll.as_ref(),Some(ArtifactMediaExportPoll::Complete(_)))){match plugin_retain_media_export_result(runtime,instance_id,loan,poll,status,cx).await{Ok(ready)=>original_media_poll_ready=ready,Err(failure)=>{original_media_failure=Some(failure);original_media_poll_ready=false}}}
                !original_media_poll_ready
            },
            Some(protocol::AppCommand::TakeMediaExportChunk{..})=>{
                let(loan,receiver,terminal)=owner.media_chunk_parts()?;match plugin_take_media_export_chunk(runtime,instance_id,loan,receiver,terminal,cx).await{Ok(ready)=>!ready,Err(failure)=>{original_media_failure=Some(failure);true}}
            },
            Some(protocol::AppCommand::MediaOut{port,..})=>{
                let grant=cx.retained_grant();let(mut spent,mut received)=(Default::default(),Default::default());let mut recipient=semio_framework_job_receiving::OriginalJobConstructionRecipient::new(grant,Default::default(),&mut spent,&mut received);let artifact=semio_framework_value_native_owned::native_decoding::OriginalConstructionAuthority::new(semio_framework_job_receiving::OriginalJobConstructionDriver).with_loan(&mut recipient,|construction|identity.encode(|native|native.with_construction_recipient(construction,|native|{let mut encoder=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,grant);let result=::semio_framework_async::poll::resolve_ready(plugin_produce_media(runtime,instance_id,port,"",&mut encoder,cx));cx.consume_retained(encoder.progress()).map_err(semio_plugin_decl_app::MediaArtifactOperationFailure::from)?;result})))?;
                match artifact{Ok(result)=>state.media_artifact=result,Err(semio_plugin_decl_app::MediaArtifactOperationFailure::Original(failure))=>original_media_failure=Some(failure.into()),Err(semio_plugin_decl_app::MediaArtifactOperationFailure::Domain(source))=>original_media_domain=Some(source)};
                state.media_artifact.is_none()
            },
            Some(protocol::AppCommand::LoadWindowConfig{..})=>{
                let(entry,load)=owner.window_load_parts()?;
                let result=with_instances_original_mut(runtime,|list|{let mut instance=find_instance(list,instance_id)?;instance.app.advance_window_config_load(load,entry,cx).map_err(Into::into)}).await;
                match result{Ok(ready)=>!ready,Err(failure)=>{original_media_failure=Some(failure.into());true}}
            },
            Some(protocol::AppCommand::ConfigCommand{..})=>{
                let meta=ActionMeta{ expected_document_revision:None,actor:instance_actor(runtime,instance_id).await?.into(),instance_id,view_state:None};let command=owner.configuration_bytes_mut()?;
                let result=with_instances_original_mut(runtime,|list|{let mut instance=find_instance(list,instance_id)?;::semio_framework_async::poll::resolve_ready(instance.app.dispatch_config_command(command,&meta,identity,cx)).map_err(Into::into)}).await;
                match result{Ok(result)=>state.configuration=result,Err(failure)=>original_media_failure=Some(failure.into())}state.configuration.is_none()
            },
            Some(protocol::AppCommand::PureCommand{command,head,..})=>{
                if state.refused.is_some(){
                    !with_instances_original_mut(runtime,|list|{let mut instance=find_instance(list,instance_id)?;instance.app.retire_refused_preview(cx).map_err(Into::into)}).await?
                }else{
                let actor=instance_actor(runtime,instance_id).await?;
                let request:semio_framework::kernel::PureCommandRequest=decode_wire_serialized(command).await?;
                request.refuse_unchecked_document_witness()?;
                let view_state=(if let Some(view)=request.view_state{Some(view)}else{with_instances_original_mut(runtime,|list|Ok(find_instance(list,instance_id)?.surface_contexts.view().cloned())).await?}).map(std::sync::Arc::new);
                let result:Result<Option<(semio_framework::kernel::InvocationResult,EmitWire)>,semio_framework_job::OriginalTurnFailure>=match request.invocation{
                    semio_framework::kernel::PureInvocation::Command(invocation) if matches!(&invocation.address.owner,semio_framework::manifest::CommandOwnerAddress::Plugin{..})=>{
                    let program=runtime.plugin.borrow();
                    let program=program.as_ref().ok_or_else(||plugin_internal_fault("preview command plugin is unavailable"))?;
                    let arguments=DslValue::Object(invocation.arguments.into_iter().collect());
                    match program.handle_plugin_command(&semio_framework::manifest::CommandInvocationView{address:&invocation.address,arguments:&arguments},&ActionMeta{expected_document_revision:None,actor:actor.into(),instance_id,view_state}){Err(fault)=>Err(fault.into()),Ok(result)=>
                    if !result.mutations.is_empty()||!result.requested_effects.is_empty()||!result.events.is_empty()||result.history_patch.is_some()||!result.inverse_group.mutations.is_empty()||!result.inverse_group.inverse_mutations.is_empty()||!result.inverse_group.member_edits.is_empty()||!matches!(result.ui_scope,semio_framework::kernel::UiDirtyScope::None){Err(Fault::new(FaultOrigin::Framework,FaultCode::new("plugin.unavailable"),"this plugin command requires the live shell command executor for its mutations, effects, events or view updates; attach its live shell and invoke through that owned command route").into())}else{Ok(Some((result,EmitWire::default())))}}
                },_=>{
                    with_instances_original_mut(runtime,|list|{let mut instance=find_instance(list,instance_id)?;let meta=ActionMeta{expected_document_revision:None,actor:actor.into(),instance_id,view_state};if !instance.app.original_command_frame_pending()&&!::semio_framework_async::poll::resolve_ready(instance.app.hydrate_pure_head(head,cx))?{return Ok(None)}let result=::semio_framework_async::poll::resolve_ready(instance.app.handle_command_frame(command,&meta,identity,cx))?;Ok(result.map(|result|(result,::semio_framework_async::poll::resolve_ready(instance.app.take_last_emit_wire()).unwrap_or_default())))}).await.map_err(semio_framework_job::OriginalTurnFailure::from)
                }
                };
                match result{Ok(result)=>{state.preview=result;state.preview.is_none()},Err(failure)=>match semio_plugin_runtime_ops::ops_ingress::original_manifest_receiving::refusal_answer(&failure){Some(fault)=>{state.refused=Some(fault);true},None=>{original_media_failure=Some(failure.into());true}}}
                }
            },
            _=>false,
        };
        if media_pending {
            if original_media_failure.is_some() || original_media_domain.is_some() {
                retain_decoded_exchange_failure(command, original_media_failure, (cx.operation(), cx.generation()), original_media_domain);
            } else if advance_media_operation {
                return with_instances_original_mut(runtime, |list| {
                    let mut instance = find_instance(list, instance_id)?;
                    semio_plugin_runtime_ops::ops_typed_operations::advance_original_media_operation_output(&mut instance.app, instance_id, identity, cx)
                }).await;
            }
            cx.note_silent_gate("exchange#media-in-pending",None);
            return Ok(PluginExchangeOutput::default());
        }
        let original_media_complete=owner.original_media_finished();let mut original_media_descriptor=None;
        let command=if let Some((command,descriptor))=state.media_input.as_mut(){original_media_descriptor=Some(descriptor);command}else{if !owner.capture_dispatch_step(&mut state.dispatch,cx)?{cx.note_silent_gate("exchange#dispatch-capture-pending",None);return Ok(PluginExchangeOutput::default())}state.dispatch.as_mut().expect("actual Source receiver owns its dispatched command")};
        match command {
            protocol::AppCommand::Presence { .. } => unreachable!("Presence commands are admitted from their fixed header before whole-command decoding"),
            protocol::AppCommand::LocalInteractionQuery { .. } => arm_local_interaction_query(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::ConfigCommand{seq,command}=>{
                assert_eq!(command.capacity(),0,"configuration native job must own the exact original raw allocation before dispatch donation");let result=state.configuration.as_ref().expect("original configuration completes before decoded command donation");flags.mutated=true;frames.push(protocol::AppFrame::Done{in_reply_to:*seq});push_invocation_side_frames(&mut effect_bytes,&mut event_bytes,&result).await;
            }
            protocol::AppCommand::Command { .. } => unreachable!("original manifest receiver dispatches before source consumption"),
            protocol::AppCommand::CommandText { seq, line: _ } => {
                push_os_fault(&mut frames, Some(*seq), "unsupported", "CommandText not yet wired".into()).await;
            }
            protocol::AppCommand::ContextMenu { .. } => arm_context_menu(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::ArtifactCommand { .. } => unreachable!("original artifact receiver dispatches before source consumption"),
            protocol::AppCommand::ApplyEnvelopes { .. } => arm_apply_envelopes(runtime, instance_id, identity, cx, &mut frames, &mut flags, command).await?,
            protocol::AppCommand::ReadDocument { seq } => match plugin_document_pack(runtime, instance_id).await {
                Ok(files) => frames.push(protocol::AppFrame::Document { in_reply_to: *seq, pack: files.pack, spr: files.spr, ops: files.ops }),
                Err(fault) => push_app_fault(&mut frames, Some(*seq), fault).await,
            },
            protocol::AppCommand::LoadChildren { .. } => arm_load_children(runtime, instance_id, identity, &mut frames, &mut flags, command).await?,
            protocol::AppCommand::ReadChildren { .. } => arm_read_children(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::ReadChildHeads { .. } => arm_read_child_heads(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::LoadDocumentArchive { .. } => {if !arm_load_document_archive(runtime, instance_id, &mut frames, command, owner.archive_parent_pages_mut(), &mut state.archive_admission, cx).await?{cx.note_silent_gate("exchange#load-archive-pending",None);return Ok(PluginExchangeOutput::default())}},
            protocol::AppCommand::MergeDocumentArchive { .. } => {if !arm_merge_document_archive(runtime,instance_id,&mut frames,command,&mut state.archive_admission,cx).await?{cx.note_silent_gate("exchange#merge-archive-pending",None);return Ok(PluginExchangeOutput::default())}},
            protocol::AppCommand::PollDocumentArchiveLoad { .. } => arm_poll_document_archive_load(runtime, instance_id, identity, cx, &mut frames, &mut flags, command).await?,
            protocol::AppCommand::CancelDocumentArchiveLoad { .. } => arm_cancel_document_archive_load(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::AcknowledgeDocumentArchiveLoad { .. } => arm_acknowledge_document_archive_load(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::BeginProjectionCapture { .. } => if let Some(output) = arm_begin_projection_capture(runtime, instance_id, &mut frames, command, cx).await? { cx.note_silent_gate("exchange#projection-begin-pending", None); return Ok(output); },
            protocol::AppCommand::PollProjectionCapture { .. } => if let Some(output) = arm_poll_projection_capture(runtime, instance_id, identity, cx, &mut frames, command).await? { cx.note_silent_gate("exchange#projection-poll-pending", None); return Ok(output); },
            protocol::AppCommand::ReadProjectionCapturePage { .. } => if let Some(output) = arm_read_projection_capture_page(runtime, instance_id, &mut state.projection_page, cx, &mut frames, command).await? { cx.note_silent_gate("exchange#projection-page-pending", None); return Ok(output); },
            protocol::AppCommand::CancelProjectionCapture { .. } | protocol::AppCommand::AcknowledgeProjectionCapture { .. } => if let Some(output) = arm_close_projection_capture(runtime, instance_id, identity, cx, &mut frames, command).await? { cx.note_silent_gate("exchange#projection-close-pending", None); return Ok(output); },
            protocol::AppCommand::ReadDocumentIdentity { .. } => arm_read_document_identity(runtime, instance_id, identity, &mut frames, command).await?,
            protocol::AppCommand::ReadDocumentArchive { .. } => arm_read_document_archive(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::ReadHistory { .. } => arm_read_history(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::LoadConfig { .. } => arm_load_config(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::ReadConfig { .. } => arm_read_config(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::ReadDraft { .. } => arm_read_draft(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::ReadState { .. } => arm_read_state(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::LoadWindowConfig { .. } => arm_load_window_config(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::ReadWindowConfigs { .. } => arm_read_window_configs(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::MediaIn { seq, ref descriptor, ref data, .. } if original_media_complete => {
                assert!(descriptor.is_empty() && data.is_empty(), "original media source must be donated before completion");
                if let Some(fault) = owner.original_media_fault() {
                    let fault = fault.into_fault();
                    command_terminal_fault = Some(semio_framework_diagnostic::encode_fault_bytes(&fault));
                    push_app_fault(&mut frames, Some(*seq), fault).await;
                } else if let Some(archive) = state.media_archive.as_mut() {
                    let witness = owner.original_archive_witness().ok_or_else(|| semio_framework_value::ValueError::invariant("archive result lost its mounted document witness"))?;
                    let grant = cx.retained_grant();
                    if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < 2 || grant.maximum_items < 2 || grant.maximum_copy_bytes < std::mem::size_of::<bool>() || grant.maximum_depth == 0 { return Ok(PluginExchangeOutput::default()); }
                    let bytes = std::mem::size_of::<bool>();let current = cx.retained_progress();
                    current.checked_add(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                    let loan = semio_framework_value::RetainedCloneGrant { maximum_items: (grant.maximum_items - 1).min(usize::MAX - current.copied_items - 1), maximum_copy_bytes: (grant.maximum_copy_bytes - bytes).min(usize::MAX - current.copied_bytes - bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.min(usize::MAX - current.retained_capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.min(usize::MAX - current.released_bytes), ..grant };
                    cx.consume_fuel(1);
                    let admitted = cx.with_retained_loan(loan, |cx| ::semio_framework_async::poll::resolve_ready(with_instances_original_mut(runtime, |list| {
                        let mut instance = find_instance(list, instance_id)?;
                        if instance.app.document_witness_state() != Some(witness) { return Err(semio_framework_value::ValueError::invariant("archive target changed before admission").into()); }
                        let admitted = instance.app.begin_document_archive_load(*seq, archive, &mut state.archive_admission, cx)?;
                        if admitted { instance.cell.pending_effects.retain(); }
                        Ok(admitted)
                    })).map_err(Into::into))?;
                    if !admitted { return Ok(PluginExchangeOutput::default()); }
                    owner.arm_archive_abandon(cx)?;
                    frames.push(protocol::AppFrame::DocumentArchiveLoad { in_reply_to: *seq, status: protocol::DocumentArchiveLoadStatus { operation: *seq, state: protocol::DocumentArchiveLoadState::Pending, completed: 0, total: 0, ahead: 0, fault: Vec::new() } });
                } else {
                    flags.mutated = true;
                    frames.push(protocol::AppFrame::Done { in_reply_to: *seq });
                }
            },
            protocol::AppCommand::MediaIn { .. } => {if !arm_media_in(runtime, instance_id, cx, &mut frames, &mut flags, command,original_media_descriptor.take().expect("original media descriptor was donated with its command"),&mut state.media_archive,&mut state.archive_admission).await?{return Ok(PluginExchangeOutput::default())}},
            protocol::AppCommand::MediaOut{seq,port,..}=>{let artifact=state.media_artifact.take().expect("original media encoding completes before command donation");frames.push(protocol::AppFrame::Media{in_reply_to:*seq,port:std::mem::take(port),descriptor:encode_wire_serialized(&artifact.descriptor),data:artifact.data});},
            protocol::AppCommand::SubmitMediaExport { .. } => arm_submit_media_export(&mut frames, owner, command).await?,
            protocol::AppCommand::PollMediaExport { .. } => arm_poll_media_export(&mut frames, owner, command).await?,
            protocol::AppCommand::CancelMediaExport { .. } => arm_cancel_media_export(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::TakeMediaExportChunk{seq,handle}=>{let(data,terminal)=owner.take_media_chunk();frames.push(protocol::AppFrame::MediaExportChunk{in_reply_to:*seq,handle:std::mem::take(handle),data:data.unwrap_or_default(),terminal});},
            protocol::AppCommand::MediaFingerprint { .. } => arm_media_fingerprint(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::PureCommand{seq,..}=>if let Some(fault)=state.refused.take(){push_app_fault(&mut frames,Some(*seq),fault).await}else{let(result,EmitWire{document:document_ops,config:config_ops,draft:draft_ops,children:child_ops})=state.preview.as_mut().expect("original preview completes before decoded command donation");flags.mutated=true;frames.push(protocol::AppFrame::Emit{in_reply_to:*seq,document_ops:std::mem::take(document_ops),config_ops:std::mem::take(config_ops),draft_ops:std::mem::take(draft_ops),output:encode_wire_serialized(&result.output),diagnostics:encode_wire_serialized(&result.diagnostics),child_ops:std::mem::take(child_ops)});push_invocation_side_frames(&mut effect_bytes,&mut event_bytes,&result).await;},
            protocol::AppCommand::TransactionPrepare { .. } => arm_transaction_prepare(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::TransactionCommit { .. } | protocol::AppCommand::TransactionUndo { .. } | protocol::AppCommand::TransactionRedo { .. } | protocol::AppCommand::ApplyViewOps { .. } => arm_transaction_publication(runtime, instance_id, identity, &mut frames, &mut flags, command, cx).await?,
            protocol::AppCommand::TransactionRollback { .. } => arm_transaction_rollback(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::OpenArtifact { .. } => arm_open_artifact(&mut frames, &mut effect_bytes, command).await?,
            protocol::AppCommand::SetDefaultApp { .. } => arm_set_default_app(&mut frames, &mut effect_bytes, command).await?,
            protocol::AppCommand::ClearDefaultApp { .. } => arm_clear_default_app(&mut frames, &mut effect_bytes, command).await?,
            protocol::AppCommand::SetMergePolicy { .. } => arm_set_merge_policy(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::ResolveConflict { .. } => arm_resolve_conflict(runtime, instance_id, &mut frames, command).await?,
            protocol::AppCommand::ReadConflicts { .. } => arm_read_conflicts(runtime, instance_id, &mut frames, command).await?,
        }
        }
    }
    let output=finish_exchange(runtime,instance_id,identity,cx,state,command_terminal_fault,presence_pending,presence_terminal,presence_terminal_fault,flags).await?;state.applied=true;Ok(output)
}

pub fn retain_decoded_exchange_failure(slot:&mut Option<(u64,PluginCommandIngress)>,failure:Option<semio_framework_job::OriginalTurnFailure>,identity:(semio_framework_job::OperationId,semio_framework_job::Generation),raw_media:Option<semio_plugin_decl_app::MediaArtifactError>){
    let Some((seq,PluginCommandIngress::Decoded(owner)))=slot.take()else{unreachable!("decoded exchange retains its exact Source owner")};*slot=Some((seq,PluginCommandIngress::FailedDecoded{owner,failure,identity,close_failure:None,compound:None,raw_media}));
}
