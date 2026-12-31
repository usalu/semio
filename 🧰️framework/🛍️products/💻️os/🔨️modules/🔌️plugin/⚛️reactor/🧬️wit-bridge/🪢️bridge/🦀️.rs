//! 🪢️ The wasm32-wasip2 translation between the WIT reactor world and the kernel types.

use crate::wire_payload::pack_wit_field;
use semio_plugin_reactor_core::ARMED_TIMERS;
use semio_framework::kernel::{ActorInstanceLifecycleReceipt, ActorUiPatchReceipt, Effect, Event, MessageEndpoint, TurnStatus, UiPatch};
use std::cell::RefCell;
#[cfg(all(target_arch = "wasm32", target_env = "p2"))]
use semio_framework::kernel::{RequestOutcome, UiPatchOp};
use semio_plugin_reactor_surfaces::checkpoint;
use semio_plugin_reactor_surfaces as cold_pair;
use semio_plugin_reactor_turn as turn;
use semio_ui_contract as ui_contract;
/// 🧭️ `reactor`/`jobs`/`checkpoint`/`describe` are the only interfaces `world actor` directly
/// `export`s, so wit-bindgen only aliases THEIR top-level types under `exports::…`. `effects`/
/// `events`/`ui`/`types` are merely `use`d by `reactor.wit` (design-abi.md §1/§4) — their own
/// payload records live at the plain (non-`exports::`) path alongside the `pure` import, one
/// level down from where the nesting stops being re-aliased. Verified empirically: a
/// deliberately wrong `wit::OpenWindowEffect` import made `cargo check --target wasm32-wasip2`
/// emit `help: consider importing … effects::OpenWindowEffect`
/// (and the `events`/`ui` siblings the same way) — not guessed.
use semio_plugin_abi::wasip2::semio::framework::capabilities as wit_capabilities;
use semio_plugin_abi::wasip2::semio::framework::effects as wit_effects;
use semio_plugin_abi::wasip2::semio::framework::events as wit_events;
use semio_plugin_abi::wasip2::semio::framework::instance_lifetime as wit_lifetime;
use semio_plugin_abi::wasip2::semio::framework::types as wit_types;
use semio_plugin_abi::wasip2::semio::framework::ui as wit_ui;

semio_plugin_abi::component_persistent_local! {
    /// 📬️ Original event donors awaiting kernel admission, in host delivery order.
    static PENDING_EVENTS: RefCell<crate::pending_events::PendingEvents<Event, 1024>> = RefCell::new(crate::pending_events::PendingEvents::new());

    /// 📥️ The one command-ingress page staged for the next turn, and the one cold document-pair
    /// page beside it. Staged by their own exports and TAKEN by `poll`, never left behind.
    static STAGED_PAGES: RefCell<StagedTurnPages> = RefCell::new(StagedTurnPages { command: None, cold_pair: None, source: Vec::new() });
}

/// 📦️ Both pages are BOXED. A staged `FixedCommandPage` is 4 KiB by value, and every `.with()`
/// take on the deepest frame of the turn would memcpy it across the guest's 64 KiB shadow stack —
/// measured as `memory fault at wasm address 0xffff3798`, a stack-pointer underflow, on turn 0.
#[derive(Default)]
struct StagedTurnPages {
    pub command: Option<(semio_framework::kernel::CommandPageCursor, Box<semio_framework::kernel::FixedCommandPage>)>,
    pub cold_pair: Option<Box<semio_framework::kernel::ColdDocumentPairPage>>,
    pub source: Vec<(semio_framework::kernel::CommandPageCursor, Vec<u8>)>,
}

fn staging_fault(reason: &'static str) -> semio_framework::Fault {
    semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("plugin.turn-page-staging"), reason)
}

/// 📥️ `reactor::stage-command-page` body — see the WIT for why the page is staged instead of
/// riding `poll`'s parameter list.
pub async fn stage_command_page(cursor: semio_plugin_abi::wasip2::exports::semio::framework::reactor::CommandPageCursor, bytes: Vec<u8>) -> Result<(), semio_framework::Fault> {
    if cursor.kind == semio_framework::kernel::NATURAL_SOURCE_COMMAND_KIND {
        return stage_natural_source_page(wit_command_cursor_to_kernel(cursor), bytes);
    }
    let staged = wit_command_page_to_kernel(cursor, bytes)?;
    let staged = (staged.0, Box::new(staged.1));
    STAGED_PAGES.with(|pages| {
        let mut pages = pages.try_borrow_mut().map_err(|_| staging_fault("turn page staging authority busy"))?;
        if pages.command.is_some() {
            return Err(staging_fault("a command page is already staged for the next turn"));
        }
        pages.command = Some(staged);
        Ok(())
    })
}

/// 📚️ Natural file pages are larger than a command page and several of them ride one turn.
fn stage_natural_source_page(cursor: semio_framework::kernel::CommandPageCursor, bytes: Vec<u8>) -> Result<(), semio_framework::Fault> {
    use semio_plugin_reactor_lifecycle::instance_lifetime::{NATURAL_SOURCE_PAGES_PER_TURN, NATURAL_SOURCE_PAGE_BYTES};
    if bytes.len() > NATURAL_SOURCE_PAGE_BYTES as usize {
        return Err(staging_fault("a natural file page exceeds its page extent"));
    }
    STAGED_PAGES.with(|pages| {
        let mut pages = pages.try_borrow_mut().map_err(|_| staging_fault("turn page staging authority busy"))?;
        if pages.source.len() >= NATURAL_SOURCE_PAGES_PER_TURN {
            return Err(staging_fault("too many natural file pages are staged for the next turn"));
        }
        pages.source.push((cursor, bytes));
        Ok(())
    })
}

/// 🧊️ `reactor::stage-cold-pair-page` body — the cold-pair twin of [`stage_command_page`].
pub async fn stage_cold_pair_page(page: semio_plugin_abi::wasip2::exports::semio::framework::reactor::ColdDocumentPairPage) -> Result<(), semio_framework::Fault> {
    let staged = Box::new(wit_cold_pair_page_to_kernel(page)?);
    STAGED_PAGES.with(|pages| {
        let mut pages = pages.try_borrow_mut().map_err(|_| staging_fault("turn page staging authority busy"))?;
        if pages.cold_pair.is_some() {
            return Err(staging_fault("a cold document-pair page is already staged for the next turn"));
        }
        pages.cold_pair = Some(staged);
        Ok(())
    })
}

/// 📥️ Preserves a borrowed donor on a returned error or a dropped poll future.
struct EventCrossing(Option<Event>);

impl Drop for EventCrossing {
    fn drop(&mut self) {
        PENDING_EVENTS.with(|pending| pending.borrow_mut().finish(self.0.take()));
    }
}

/// 🧾️ Actor closure and succession wait while a previous host event still has an owner.
pub fn event_held() -> bool {
    PENDING_EVENTS.with(|pending| pending.borrow().held())
}

/// ▶️ The real `reactor::poll` body — see module doc for the shape. `events`/`budget` are the
/// WIT-generated types from `exports::semio::framework::reactor`; the return is that same
/// module's `TurnResult`. The turn's pages come from [`STAGED_PAGES`], which this call empties.
pub async fn poll<PA: semio_plugin_reactor_app::PluginApp + 'static>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,
    state: std::pin::Pin<&turn::ReactorTurnState>,
    events: Vec<semio_plugin_abi::wasip2::exports::semio::framework::reactor::Event>,
    budget: semio_plugin_abi::wasip2::exports::semio::framework::reactor::Budget,
    identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,
    cx:&mut semio_framework_job::StepContext<'_>,
) -> Result<semio_plugin_abi::wasip2::exports::semio::framework::reactor::TurnResult, semio_framework_job::OriginalTurnFailure> {
    turn::note_turn_events(events.len(), wit_events_payload_bytes(&events));
    if events.len() > 1 { return Err(staging_fault("a reactor turn admits at most one event").into()); }
    let kernel_budget = semio_framework::kernel::Budget { retained:wit_retained_input_to_kernel(budget.retained)?, retained_policy:wit_retained_grant_to_kernel(budget.retained_policy)?,work_fuel:budget.work_fuel, fuel: budget.fuel, deadline_us: budget.deadline_us, max_effects: budget.max_effects, max_patch_bytes: budget.max_patch_bytes, max_frames: budget.max_frames };
    let incoming = events.into_iter().next().map(wit_event_to_kernel);
    let mut crossing = EventCrossing(PENDING_EVENTS.with(|pending| pending.borrow_mut().begin(incoming))
        .map_err(|_| staging_fault("reactor event admission is busy or full"))?);
    let staged = STAGED_PAGES.with(|pages| pages.try_borrow_mut().map(|mut pages| std::mem::take(&mut *pages)).map_err(|_| staging_fault("turn page staging authority busy")))?;
    let mut command = staged.command.map(|(cursor, page)| (cursor, *page));
    runtime.guest_lifetimes.try_borrow_mut().map_err(|_| staging_fault("natural source lifetime is busy"))?.stage_natural_source_pages(staged.source);
    let mut result = turn::poll_kernel_output(runtime, state, &mut crossing.0, &mut command, staged.cold_pair.as_deref(), kernel_budget, |result| kernel_turn_result_to_wit(result, budget), |_, prepared| prepared, identity,cx).await?;
    drop(crossing);
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor::TurnStatus as WireStatus;
    if matches!(result.status, WireStatus::Idle) && event_held() { result.status = WireStatus::MoreWork; }
    Ok(result)
}

/// 🩺️ Bulk bytes a turn's events carry across the component boundary — every `pack`/`list<u8>`
/// field, which is all a turn can retain that scales with its input. Fixed-shape variants
/// (`timer`, `wake`, `surface-resized`, …) contribute nothing by construction, so a turn reading
/// `eventsBytes=0` genuinely carried no payload. Read by the per-turn guest memory trace.
fn wit_events_payload_bytes(events: &[semio_plugin_abi::wasip2::exports::semio::framework::reactor::Event]) -> usize {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;
    let declaration_bytes = |value: &wit_events::NaturalSourceDeclaration| value.format_kind.len() + value.extension.len() + value.media_type.len();
    let completion_bytes = |outcome: &wit_events::CompletionResult| match outcome {
        wit_events::CompletionResult::Ok(pack) | wit_events::CompletionResult::Fault(pack) => pack.len(),
    };
    events
        .iter()
        .map(|event| match event {
            wit::Event::InstanceOpen(open) => (match &open.purpose {
                wit_events::ActorInstanceOpenPurpose::Ordinary => 0,
                wit_events::ActorInstanceOpenPurpose::NaturalSource(launch) => declaration_bytes(&launch.declaration),
            }) + open.config.len() + open.quotas.len() + open.assets.iter().map(|(name, pack)| name.len() + pack.len()).sum::<usize>(),
            wit::Event::QuotaChanged(changed) => changed.quotas.len(),
            wit::Event::NaturalSourcePrepare(event) => declaration_bytes(&event.declaration) + event.action.as_ref().map_or(0, |action| action.id.len() + action.args.len()),
            wit::Event::MountedDownloadControl(event) => event.operation_id.len()+event.generation.len()+event.offset.len()+event.action.len(),
            wit::Event::WindowSelectionControl(event) => event.phase.len(),
            wit::Event::FolderArchiveLoad(event) => event.request.len(),
            wit::Event::NaturalSourceControl(event) => event.loan.operation_id.len() + event.loan.generation.len() + declaration_bytes(&event.loan.declaration),
            wit::Event::OriginalMediaControl(event) => event.loan.operation_id.len() + event.loan.generation.len() +
                event.loan.base_revision.len() + event.loan.document_id.len() + match &event.control {
                    wit_events::OriginalMediaControl::Begin(begin) => begin.name.len() + begin.media_type.len(), _ => 0,
                },
            wit::Event::UiIntent(intent) => intent.intent.len(),
            wit::Event::SurfaceVisible(visible) => visible.body_key.len() + visible.view_state.len(),
            wit::Event::StagedFormRequested(requested) => requested.surface.len() + requested.body_key.len() + requested.request.len(),
            wit::Event::PatchRejected(rejected) => rejected.reason.len(),
            wit::Event::Completed(completed) | wit::Event::DocumentOriginalCompleted(completed) => completion_bytes(&completed.outcome),
            wit::Event::HttpChunk(chunk) => chunk.params.bytes.len(),
            wit::Event::JobProgress(progress) => progress.progress.len(),
            wit::Event::JobCompleted(completed) => completion_bytes(&completed.outcome),
            wit::Event::RunJob(run) => run.kind.len() + run.input.len(),
            wit::Event::Message(message) => message.payload.len(),
            wit::Event::Request(request) => request.params.capability.len() + request.params.payload.len(),
            wit::Event::InstanceClose(_) | wit::Event::InstanceLifecycleAck(_) | wit::Event::Activate(_) | wit::Event::SuspendRequest(_) | wit::Event::CapabilityChanged(_) => 0,
            wit::Event::SurfaceHidden(_) | wit::Event::SurfaceResized(_) | wit::Event::PatchAck(_) | wit::Event::Timer(_) | wit::Event::Wake => 0,
        })
        .sum()
}

/// 📄️ Lifts one staged command page into the kernel's fixed 4 KiB owner. The bytes arrive as a
/// `list<u8>` the guest owns and drops; the fixed page they are copied into is the authority the
/// ingress assembler reads.
fn wit_command_page_to_kernel(
    cursor: semio_plugin_abi::wasip2::exports::semio::framework::reactor::CommandPageCursor,
    bytes: Vec<u8>,
) -> Result<(semio_framework::kernel::CommandPageCursor, semio_framework::kernel::FixedCommandPage), semio_framework::Fault> {
    if bytes.len() > semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES {
        return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("plugin.command-page-lift-cap"), "fixed command page declares more than 4096 bytes"));
    }
    let length = bytes.len() as u32;
    let mut fixed = [0; semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES];
    fixed[..bytes.len()].copy_from_slice(&bytes);
    let bytes = semio_framework::kernel::FixedCommandPage::try_from_array(fixed, length)?;
    Ok((wit_command_cursor_to_kernel(cursor), bytes))
}

fn wit_command_cursor_to_kernel(cursor: semio_plugin_abi::wasip2::exports::semio::framework::reactor::CommandPageCursor) -> semio_framework::kernel::CommandPageCursor {
    semio_framework::kernel::CommandPageCursor {
        owner: cursor.owner,
        generation: cursor.generation,
        command_index: cursor.command_index,
        command_count: cursor.command_count,
        instance: cursor.instance,
        seq: cursor.seq,
        kind: cursor.kind,
        page_index: cursor.page_index,
        page_count: cursor.page_count,
        item_count: cursor.item_count,
        metadata: cursor.metadata,
    }
}

#[doc(hidden)]
pub fn kernel_command_cursor_to_wit(cursor: &semio_framework::kernel::CommandPageCursor) -> semio_plugin_abi::wasip2::exports::semio::framework::reactor::CommandPageCursor {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;
    wit::CommandPageCursor {
        owner: cursor.owner,
        generation: cursor.generation,
        command_index: cursor.command_index,
        command_count: cursor.command_count,
        instance: cursor.instance,
        seq: cursor.seq,
        kind: cursor.kind,
        page_index: cursor.page_index,
        page_count: cursor.page_count,
        item_count: cursor.item_count,
        metadata: cursor.metadata,
    }
}

/// 💤️ Canonical cursor payload for the scalar idle command-ingress record.
fn idle_command_cursor_to_wit() -> semio_plugin_abi::wasip2::exports::semio::framework::reactor::CommandPageCursor {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;
    wit::CommandPageCursor { owner: 0, generation: 0, command_index: 0, command_count: 0, instance: 0, seq: 0, kind: 0, page_index: 0, page_count: 0, item_count: 0, metadata: 0 }
}

/// 🔢️ Kernel command ingress → scalar WIT record, avoiding nested variant discriminants in async results.
fn kernel_command_ingress_to_wit(status: semio_framework::kernel::CommandIngressStatus) -> semio_plugin_abi::wasip2::exports::semio::framework::reactor::CommandIngressStatus {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;
    if let semio_framework::kernel::CommandIngressStatus::WindowSelectionAck(ack) = &status {
        return wit::CommandIngressStatus {kind:0,cursor:idle_command_cursor_to_wit(),fault:Vec::new(),natural_source_ack:None,original_media_ack:None,mounted_download_ack:None,window_selection_ack:Some(wit::WindowSelectionAck{instance:ack.instance,activation_generation:ack.activation_generation,action_sequence:ack.action_sequence,operation:ack.operation,operation_generation:ack.operation_generation,page_generation:ack.page_generation,sequence:ack.sequence,attempt:ack.attempt,request_id:ack.request_id,phase:ack.phase.clone(),result:ack.result})};
    }
    if let semio_framework::kernel::CommandIngressStatus::MountedDownloadAck(ack) = &status {
        return wit::CommandIngressStatus { kind:0, cursor:idle_command_cursor_to_wit(), fault:Vec::new(), natural_source_ack:None, original_media_ack:None, window_selection_ack:None, mounted_download_ack:Some(wit::MountedDownloadAck { instance:ack.instance, activation_generation:ack.activation_generation, operation_id:ack.operation_id.clone(), generation:ack.generation.clone(), offset:ack.offset.clone(), action:ack.action.clone(), length:ack.length, chunk:ack.chunk.as_ref().map(|chunk|wit::MountedDownloadChunk{offset:chunk.offset.clone(),bytes:chunk.bytes.clone(),output_closed:chunk.output_closed}), acknowledged:ack.acknowledged, source_closed:ack.source_closed }) };
    }
    if let semio_framework::kernel::CommandIngressStatus::OriginalMediaAck(ack) = status {
        return wit::CommandIngressStatus {
            kind: 0, cursor: idle_command_cursor_to_wit(), fault: Vec::new(), natural_source_ack: None, window_selection_ack:None, mounted_download_ack:None,
            original_media_ack: Some(wit::OriginalMediaAck {
                loan: wit_events::OriginalMediaLoan {
        operation_id: ack.loan.operation_id, generation: ack.loan.generation,
        instance_id: ack.loan.instance_id, document_id: ack.loan.document_id, base_revision: ack.loan.base_revision,
    }, owner: ack.owner, seq: ack.seq, kind: ack.kind, extent: ack.extent,
                phase: match ack.phase { semio_framework::kernel::OriginalMediaWirePhase::Begin => wit::OriginalMediaPhase::Begin, semio_framework::kernel::OriginalMediaWirePhase::Page => wit::OriginalMediaPhase::Page, semio_framework::kernel::OriginalMediaWirePhase::Complete => wit::OriginalMediaPhase::Complete, semio_framework::kernel::OriginalMediaWirePhase::Cancel => wit::OriginalMediaPhase::Cancel, semio_framework::kernel::OriginalMediaWirePhase::CustodyPage => wit::OriginalMediaPhase::CustodyPage, semio_framework::kernel::OriginalMediaWirePhase::CustodyAck => wit::OriginalMediaPhase::CustodyAck }, result: match ack.result { semio_framework::kernel::OriginalMediaWireResult::Retry => wit::OriginalMediaResult::Retry, semio_framework::kernel::OriginalMediaWireResult::Pending => wit::OriginalMediaResult::Pending, semio_framework::kernel::OriginalMediaWireResult::Accepted => wit::OriginalMediaResult::Accepted, semio_framework::kernel::OriginalMediaWireResult::Stale => wit::OriginalMediaResult::Stale, semio_framework::kernel::OriginalMediaWireResult::Refused => wit::OriginalMediaResult::Refused }, page_index: ack.page_index, commit: ack.commit.map(|commit| wit::OriginalMediaCommit { operation: commit.operation, revision: commit.revision }), custody:ack.custody.map(|origin|wit_events::PickerCustodyIdentity{activation_generation:origin.activation_generation,action_sequence:origin.action_sequence}), preview:ack.preview.map(|page|wit::OriginalMediaPreview{extent:page.extent,offset:page.offset,bytes:page.bytes}),
            }),
        };
    }
    let (kind, cursor, fault) = match status {
        semio_framework::kernel::CommandIngressStatus::OriginalMediaAck(_) | semio_framework::kernel::CommandIngressStatus::MountedDownloadAck(_) | semio_framework::kernel::CommandIngressStatus::WindowSelectionAck(_) => unreachable!(),
        semio_framework::kernel::CommandIngressStatus::NaturalSourceAck(ack) => return wit::CommandIngressStatus {
            kind: 0, cursor: idle_command_cursor_to_wit(), fault: Vec::new(), original_media_ack: None, window_selection_ack:None, mounted_download_ack:None,
            natural_source_ack: Some(wit::NaturalSourceAck { notice: ack.notice, loan: ack.loan.map(|loan| wit_events::NaturalSourceLoan { operation_id: loan.operation_id, generation: loan.generation, instance_id: loan.instance_id, declaration: wit_events::NaturalSourceDeclaration { format_kind: loan.declaration.format_kind, extension: loan.declaration.extension, media_type: loan.declaration.media_type, binary: loan.declaration.binary }, extent: loan.extent }), owner: ack.owner, seq: ack.seq, kind: ack.kind, extent: ack.extent, phase: match ack.phase { semio_framework::kernel::NaturalSourceWirePhase::Prepare => wit::NaturalSourcePhase::Prepare, semio_framework::kernel::NaturalSourceWirePhase::Begin => wit::NaturalSourcePhase::Begin, semio_framework::kernel::NaturalSourceWirePhase::Page => wit::NaturalSourcePhase::Page, semio_framework::kernel::NaturalSourceWirePhase::Complete => wit::NaturalSourcePhase::Complete, semio_framework::kernel::NaturalSourceWirePhase::Cancel => wit::NaturalSourcePhase::Cancel }, page_index: ack.page_index, result: match ack.result { semio_framework::kernel::NaturalSourceWireResult::Retry => wit::NaturalSourceResult::Retry, semio_framework::kernel::NaturalSourceWireResult::Pending => wit::NaturalSourceResult::Pending, semio_framework::kernel::NaturalSourceWireResult::Accepted => wit::NaturalSourceResult::Accepted, semio_framework::kernel::NaturalSourceWireResult::Stale => wit::NaturalSourceResult::Stale, semio_framework::kernel::NaturalSourceWireResult::Refused => wit::NaturalSourceResult::Refused } }),
        },
        semio_framework::kernel::CommandIngressStatus::Idle => (0, idle_command_cursor_to_wit(), Vec::new()),
        semio_framework::kernel::CommandIngressStatus::PageAccepted(cursor) => (1, kernel_command_cursor_to_wit(&cursor), Vec::new()),
        semio_framework::kernel::CommandIngressStatus::Backpressure(cursor) => (2, kernel_command_cursor_to_wit(&cursor), Vec::new()),
        semio_framework::kernel::CommandIngressStatus::CommandPending(cursor) => (3, kernel_command_cursor_to_wit(&cursor), Vec::new()),
        semio_framework::kernel::CommandIngressStatus::CommandComplete(cursor) => (4, kernel_command_cursor_to_wit(&cursor), Vec::new()),
        semio_framework::kernel::CommandIngressStatus::Fault { cursor, fault } => (5, kernel_command_cursor_to_wit(&cursor), fault),
    };
    wit::CommandIngressStatus { kind, cursor, fault, original_media_ack: None, natural_source_ack: None, window_selection_ack:None, mounted_download_ack:None }
}

fn wit_cold_sha256(bytes: Vec<u8>, field: &'static str) -> Result<[u8; 32], semio_framework::Fault> {
    bytes.try_into().map_err(|_| semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("plugin.cold-pair-hash-width"), field))
}

fn wit_cold_pair_page_to_kernel(page: semio_plugin_abi::wasip2::exports::semio::framework::reactor::ColdDocumentPairPage) -> Result<semio_framework::kernel::ColdDocumentPairPage, semio_framework::Fault> {
    let header = page.header;
    let frontier = header.baseline_frontier;
    Ok(semio_framework::kernel::ColdDocumentPairPage {
        header: semio_framework::kernel::ColdDocumentPairHeader {
            lifetime: wit_lifetime_to_kernel(header.lifetime),
            transfer_generation: header.transfer_generation,
            descriptor_sha256: wit_cold_sha256(header.descriptor_sha256, "cold pair descriptor hash must be 32 bytes")?,
            baseline_frontier: semio_framework::kernel::ColdDocumentPairFrontier {
                document_id: frontier.document_id,
                head_edit_ordinal: frontier.head_edit_ordinal,
                head_edit_id: frontier.head_edit_id,
                last_commit_seq: frontier.last_commit_seq,
                chain_sha256: wit_cold_sha256(frontier.chain_sha256, "cold pair frontier hash must be 32 bytes")?,
            },
            pack_sha256: wit_cold_sha256(header.pack_sha256, "cold pair Pack hash must be 32 bytes")?,
            spr_sha256: wit_cold_sha256(header.spr_sha256, "cold pair SPR hash must be 32 bytes")?,
            aggregate_sha256: wit_cold_sha256(header.aggregate_sha256, "cold pair aggregate hash must be 32 bytes")?,
            pack_length: header.pack_length,
            spr_length: header.spr_length,
            page_count: header.page_count,
        },
        page_index: page.page_index,
        bytes: page.bytes,
    })
}

fn kernel_cold_frontier_to_wit(frontier: semio_framework::kernel::ColdDocumentPairFrontier) -> semio_plugin_abi::wasip2::exports::semio::framework::reactor::ColdDocumentPairFrontier {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;
    wit::ColdDocumentPairFrontier { document_id: frontier.document_id, head_edit_ordinal: frontier.head_edit_ordinal, head_edit_id: frontier.head_edit_id, last_commit_seq: frontier.last_commit_seq, chain_sha256: frontier.chain_sha256.to_vec() }
}

fn kernel_cold_cursor_to_wit(cursor: semio_framework::kernel::ColdDocumentPairCursor) -> semio_plugin_abi::wasip2::exports::semio::framework::reactor::ColdDocumentPairCursor {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;
    wit::ColdDocumentPairCursor { lifetime: kernel_lifetime_to_wit(cursor.lifetime), transfer_generation: cursor.transfer_generation, page_index: cursor.page_index, page_count: cursor.page_count }
}

fn kernel_cold_pair_ingress_to_wit(status: semio_framework::kernel::ColdPairIngressStatus) -> semio_plugin_abi::wasip2::exports::semio::framework::reactor::ColdPairIngressStatus {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;
    match status {
        semio_framework::kernel::ColdPairIngressStatus::Idle => wit::ColdPairIngressStatus::Idle,
        semio_framework::kernel::ColdPairIngressStatus::PageAccepted(cursor) => wit::ColdPairIngressStatus::PageAccepted(kernel_cold_cursor_to_wit(cursor)),
        semio_framework::kernel::ColdPairIngressStatus::Backpressure(cursor) => wit::ColdPairIngressStatus::Backpressure(kernel_cold_cursor_to_wit(cursor)),
        semio_framework::kernel::ColdPairIngressStatus::Loading(cursor) => wit::ColdPairIngressStatus::Loading(kernel_cold_cursor_to_wit(cursor)),
        semio_framework::kernel::ColdPairIngressStatus::Applied(receipt) => wit::ColdPairIngressStatus::Applied(wit::ColdDocumentPairApplied {
            lifetime: kernel_lifetime_to_wit(receipt.lifetime),
            transfer_generation: receipt.transfer_generation,
            baseline_frontier: kernel_cold_frontier_to_wit(receipt.baseline_frontier),
            aggregate_sha256: receipt.aggregate_sha256.to_vec(),
        }),
        semio_framework::kernel::ColdPairIngressStatus::Fault { cursor, fault } => wit::ColdPairIngressStatus::Fault(wit::ColdDocumentPairFault { cursor: kernel_cold_cursor_to_wit(cursor), fault }),
    }
}

fn decode_wire_quotas(bytes: &[u8]) -> semio_framework::kernel::QuotaSchema {
    store::pack_rt::decode_wire_value(bytes).ok().and_then(|value| semio_framework_value::FromValue::from_value(value).ok()).unwrap_or_default()
}

/// 🔀️ WIT `event` → kernel `Event`. Thin field-for-field translation — the WIT side already
/// mirrors the kernel shape (see `📓️design-abi.md` §2 / `events.wit`'s own doc comments).
#[doc(hidden)]
pub fn wit_lifetime_to_kernel(value: wit_lifetime::Lifetime) -> semio_framework::kernel::ActorInstanceLifetime {
    semio_framework::kernel::ActorInstanceLifetime { activation_generation: value.activation_generation, instance_id: value.instance_id, guest_lifetime: value.guest_lifetime }
}

#[doc(hidden)]
pub fn kernel_lifetime_to_wit(value: semio_framework::kernel::ActorInstanceLifetime) -> wit_lifetime::Lifetime {
    wit_lifetime::Lifetime { activation_generation: value.activation_generation, instance_id: value.instance_id, guest_lifetime: value.guest_lifetime }
}

#[doc(hidden)]
pub fn wit_patch_receipt_to_kernel(value: wit_lifetime::UiPatchReceipt) -> ActorUiPatchReceipt {
    ActorUiPatchReceipt { lifetime: wit_lifetime_to_kernel(value.lifetime), patch_sequence: value.patch_sequence }
}

#[doc(hidden)]
pub fn kernel_patch_receipt_to_wit(value: ActorUiPatchReceipt) -> wit_lifetime::UiPatchReceipt {
    wit_lifetime::UiPatchReceipt { lifetime: kernel_lifetime_to_wit(value.lifetime), patch_sequence: value.patch_sequence }
}

#[doc(hidden)]
pub fn wit_lifecycle_receipt_to_kernel(value: wit_lifetime::Receipt) -> ActorInstanceLifecycleReceipt {
    use semio_framework::kernel::ActorInstanceLifecycleReceipt as R;
    match value {
        wit_lifetime::Receipt::Captured(value) => R::Captured { lifetime: wit_lifetime_to_kernel(value.lifetime), request_sequence: value.request_sequence },
        wit_lifetime::Receipt::Accepted(value) => R::Accepted { lifetime: wit_lifetime_to_kernel(value.lifetime), request_sequence: value.request_sequence, close_generation: value.close_generation },
        wit_lifetime::Receipt::Retired(value) => R::Retired { lifetime: wit_lifetime_to_kernel(value.lifetime), request_sequence: value.request_sequence, close_generation: value.close_generation },
    }
}

#[doc(hidden)]
pub fn kernel_lifecycle_receipt_to_wit(value: ActorInstanceLifecycleReceipt) -> wit_lifetime::Receipt {
    use semio_framework::kernel::ActorInstanceLifecycleReceipt as R;
    match value {
        R::Captured { lifetime, request_sequence } => wit_lifetime::Receipt::Captured(wit_lifetime::CapturedReceipt { lifetime: kernel_lifetime_to_wit(lifetime), request_sequence }),
        R::Accepted { lifetime, request_sequence, close_generation } => wit_lifetime::Receipt::Accepted(wit_lifetime::CloseReceipt { lifetime: kernel_lifetime_to_wit(lifetime), request_sequence, close_generation }),
        R::Retired { lifetime, request_sequence, close_generation } => wit_lifetime::Receipt::Retired(wit_lifetime::CloseReceipt { lifetime: kernel_lifetime_to_wit(lifetime), request_sequence, close_generation }),
    }
}

/// 🧵️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (design-abi.md §4): previously always
/// `default()` — `spawn_task`'s quota gate is the first real reader of this field, so a
/// decode failure (malformed/empty pack) also falls back to `default()` rather than
/// failing `InstanceOpen` outright; a missing quota is "no limit declared", not a fault.
///
/// 🎬️ `wit-flip` (26/08/20): UI intents no longer masquerade as `app-command` — see kernel
/// `Event::UiIntent`'s own doc.
fn wit_event_to_kernel(event: semio_plugin_abi::wasip2::exports::semio::framework::reactor::Event) -> Event {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor::Event as W;
    match event {
        W::InstanceOpen(payload) => Event::InstanceOpen {
            purpose: match payload.purpose { wit_events::ActorInstanceOpenPurpose::Ordinary => semio_framework::kernel::ActorInstanceOpenPurpose::Ordinary, wit_events::ActorInstanceOpenPurpose::NaturalSource(source) => semio_framework::kernel::ActorInstanceOpenPurpose::NaturalSource { declaration: semio_framework::kernel::NaturalSourceWireDeclaration { format_kind: source.declaration.format_kind, extension: source.declaration.extension, media_type: source.declaration.media_type, binary: source.declaration.binary }, extent: source.extent } },
            request: semio_framework::kernel::ActorInstanceOpenRequest { activation_generation: payload.activation_generation, instance_id: payload.instance, request_sequence: payload.request_sequence },
            app_id: semio_framework::kernel::AppInstanceId(payload.app_id),
            actor: payload.actor,
            config: payload.config,
            assets: payload.assets,
            capabilities: Vec::new(),
            quotas: decode_wire_quotas(&payload.quotas),
        },
        W::InstanceClose(payload) => Event::InstanceClose(semio_framework::kernel::ActorInstanceCloseRequest { lifetime: wit_lifetime_to_kernel(payload.lifetime), request_sequence: payload.request_sequence }),
        W::InstanceLifecycleAck(receipt) => Event::InstanceLifecycleAck(semio_framework::kernel::ActorInstanceLifecycleAck { receipt: wit_lifecycle_receipt_to_kernel(receipt) }),
        W::Activate(payload) => Event::Activate { reason: wit_activation_to_kernel(payload.reason) },
        W::SuspendRequest(_) => Event::SuspendRequest,
        W::CapabilityChanged(payload) => Event::CapabilityChanged { change: wit_capability_change_to_kernel(payload.change) },
        W::QuotaChanged(payload) => Event::QuotaChanged { quotas: decode_wire_quotas(&payload.quotas) },
        W::UiIntent(payload) => Event::UiIntent { instance: semio_framework::kernel::PluginInstanceId(payload.instance.to_string()), intent: payload.intent, origin: payload.origin.map(|origin|semio_framework::kernel::MountedUiActionOrigin{activation_generation:origin.activation_generation,action_sequence:origin.action_sequence}) },
        W::StagedFormRequested(payload) => Event::StagedFormRequested { instance: payload.instance, surface: payload.surface, body_key: payload.body_key, request: payload.request },
        W::SurfaceVisible(payload) => Event::SurfaceVisible { surface: format!("{}:{}", payload.surface.instance, payload.surface.surface), body_key: payload.body_key, view_state: payload.view_state },
        W::StagedFormRequested(payload) => Event::StagedFormRequested { instance: payload.instance, surface: payload.surface, body_key: payload.body_key, request: payload.request },
        W::SurfaceHidden(payload) => Event::SurfaceHidden { surface: format!("{}:{}", payload.surface.instance, payload.surface.surface) },
        W::SurfaceResized(payload) => Event::SurfaceResized { surface: format!("{}:{}", payload.surface.instance, payload.surface.surface), width: payload.width, height: payload.height },
        W::PatchAck(payload) => Event::PatchAck { receipt: wit_patch_receipt_to_kernel(payload.receipt), surface: format!("{}:{}", payload.surface.instance, payload.surface.surface), revision: payload.revision },
        W::PatchRejected(payload) => Event::PatchRejected { receipt: wit_patch_receipt_to_kernel(payload.receipt), surface: format!("{}:{}", payload.surface.instance, payload.surface.surface), revision: payload.revision, reason: payload.reason },
        W::DocumentOriginalCompleted(payload) => Event::DocumentOriginalCompleted { req: semio_framework::kernel::RequestId(payload.req), result: wit_completion_to_kernel(payload.outcome) },
        W::Completed(payload) => Event::Completed { req: semio_framework::kernel::RequestId(payload.req), result: wit_completion_to_kernel(payload.outcome) },
        W::HttpChunk(payload) => Event::HttpChunk { req: semio_framework::kernel::RequestId(payload.req), bytes: payload.params.bytes, done: payload.params.done },
        W::JobProgress(payload) => Event::JobProgress { job: payload.job, progress: Some(payload.progress) },
        W::JobCompleted(payload) => Event::JobCompleted { job: payload.job, result: wit_completion_to_kernel(payload.outcome) },
        W::RunJob(payload) => Event::RunJob { job: payload.job, kind: payload.kind, input: payload.input },
        W::Message(payload) => Event::Message { source: wit_endpoint_to_kernel(payload.source), payload: payload.payload },
        W::Timer(payload) => Event::Timer { id: payload.id },
        W::OriginalMediaControl(event) => Event::OriginalMediaControl(semio_framework::kernel::OriginalMediaControlEvent {
            loan: semio_framework::kernel::OriginalMediaWireLoan {
        operation_id: event.loan.operation_id, generation: event.loan.generation,
        instance_id: event.loan.instance_id, document_id: event.loan.document_id, base_revision: event.loan.base_revision,
    }, owner: event.owner, seq: event.seq, kind: event.kind, extent: event.extent,
            control: match event.control {
                wit_events::OriginalMediaControl::Begin(begin) => semio_framework::kernel::OriginalMediaWireControl::Begin { name: begin.name, media_type: begin.media_type },
                wit_events::OriginalMediaControl::Complete(complete) => semio_framework::kernel::OriginalMediaWireControl::Complete { preview: complete.preview },
                wit_events::OriginalMediaControl::Cancel => semio_framework::kernel::OriginalMediaWireControl::Cancel,
                wit_events::OriginalMediaControl::CustodyPage => semio_framework::kernel::OriginalMediaWireControl::CustodyPage,
                wit_events::OriginalMediaControl::CustodyAck(origin) => semio_framework::kernel::OriginalMediaWireControl::CustodyAck(semio_framework::kernel::PickerCustodyIdentity{activation_generation:origin.activation_generation,action_sequence:origin.action_sequence}),
            },
        }),
        W::WindowSelectionControl(event) => Event::WindowSelectionControl(semio_framework::kernel::WindowSelectionControlEvent{instance:event.instance,activation_generation:event.activation_generation,action_sequence:event.action_sequence,operation:event.operation,operation_generation:event.operation_generation,page_generation:event.page_generation,sequence:event.sequence,attempt:event.attempt,request_id:event.request_id,phase:event.phase}),
        W::MountedDownloadControl(event) => Event::MountedDownloadControl(semio_framework::kernel::MountedDownloadControlEvent { instance:event.instance, activation_generation:event.activation_generation, operation_id:event.operation_id, generation:event.generation, offset:event.offset, action:event.action, length:event.length }),
        W::FolderArchiveLoad(event) => Event::FolderArchiveLoad(semio_framework::kernel::FolderArchiveLoadEvent { instance: event.instance, request: event.request }),
        W::NaturalSourcePrepare(event) => Event::NaturalSourcePrepare(semio_framework::kernel::NaturalSourcePrepare { instance_id: event.instance_id, seq: event.seq, declaration: semio_framework::kernel::NaturalSourceWireDeclaration { format_kind: event.declaration.format_kind, extension: event.declaration.extension, media_type: event.declaration.media_type, binary: event.declaration.binary }, extent: event.extent, action: event.action.map(|action| semio_framework::kernel::NaturalSourceWireAction { id: action.id, args: action.args }) }),
        W::NaturalSourceControl(event) => Event::NaturalSourceControl(semio_framework::kernel::NaturalSourceControlEvent { loan: semio_framework::kernel::NaturalSourceWireLoan { operation_id: event.loan.operation_id, generation: event.loan.generation, instance_id: event.loan.instance_id, declaration: semio_framework::kernel::NaturalSourceWireDeclaration { format_kind: event.loan.declaration.format_kind, extension: event.loan.declaration.extension, media_type: event.loan.declaration.media_type, binary: event.loan.declaration.binary }, extent: event.loan.extent }, owner: event.owner, seq: event.seq, kind: event.kind, extent: event.extent, control: match event.control { wit_events::NaturalSourceControl::Begin => semio_framework::kernel::NaturalSourceWireControl::Begin, wit_events::NaturalSourceControl::Complete => semio_framework::kernel::NaturalSourceWireControl::Complete, wit_events::NaturalSourceControl::Cancel => semio_framework::kernel::NaturalSourceWireControl::Cancel } }),
        W::Wake => Event::Wake,
        W::Request(payload) => Event::Request { req: semio_framework::kernel::RequestId(payload.req), from: wit_endpoint_to_kernel(payload.params.origin), capability: payload.params.capability, payload: payload.params.payload },
    }
}

/// 🎟️ Preserves broker changes as changes rather than turning them into resource shutdown.
fn wit_capability_change_to_kernel(change: wit_capabilities::CapabilityChange) -> semio_framework::kernel::CapabilityChange {
    use semio_framework::kernel::{BrokerCapabilityGrant, CapabilityChange, CapabilityId, CapabilityToken};
    let grant = |value: wit_capabilities::CapabilityGrant| BrokerCapabilityGrant {
        id: CapabilityId(value.token.id),
        token: CapabilityToken(u128::from(value.token.token)),
        scope: value.scope,
        expires_ms: value.expires_ms.and_then(|value| u64::try_from(value).ok()),
    };
    match change {
        wit_capabilities::CapabilityChange::Granted(value) => {
            let grant = grant(value);
            CapabilityChange::Granted { id: grant.id.clone(), grant }
        }
        wit_capabilities::CapabilityChange::Revoked(id) => CapabilityChange::Revoked { id: CapabilityId(id) },
        wit_capabilities::CapabilityChange::Narrowed(value) => {
            let grant = grant(value);
            CapabilityChange::Narrowed { id: grant.id.clone(), grant }
        }
    }
}

fn wit_activation_to_kernel(reason: wit_events::ActivationEvent) -> semio_framework::kernel::ActivationEvent {
    use wit_events::ActivationEvent as W;
    match reason {
        W::OnCommand(id) => semio_framework::kernel::ActivationEvent::OnCommand { id },
        W::OnViewVisible(id) => semio_framework::kernel::ActivationEvent::OnViewVisible { id },
        W::OnFileType(ext) => semio_framework::kernel::ActivationEvent::OnFileType { ext },
        W::OnArtifactKind(kind) => semio_framework::kernel::ActivationEvent::OnArtifactKind { kind },
        W::OnExtensionRequest(point) => semio_framework::kernel::ActivationEvent::OnExtensionRequest { point },
        W::OnStartupFinished => semio_framework::kernel::ActivationEvent::OnStartupFinished,
    }
}

fn wit_completion_to_kernel(result: wit_events::CompletionResult) -> RequestOutcome {
    use wit_events::CompletionResult as W;
    match result {
        W::Ok(bytes) => RequestOutcome::Ok(bytes),
        W::Fault(bytes) => RequestOutcome::Err(bytes),
    }
}

fn wit_endpoint_to_kernel(endpoint: wit_types::MessageEndpoint) -> MessageEndpoint {
    use wit_types::MessageEndpoint as W;
    match endpoint {
        W::Shell(instance) => MessageEndpoint::Shell { instance: semio_framework::kernel::PluginInstanceId(instance.to_string()) },
        W::Backbone(uri) => MessageEndpoint::Backbone { uri },
        W::PluginInstance(instance) => MessageEndpoint::PluginInstance { id: semio_framework::kernel::PluginInstanceId(instance.to_string()) },
        W::Extension(id) => MessageEndpoint::Extension { id },
        W::Topic(name) => MessageEndpoint::Topic { name },
    }
}

/// 🔀️ kernel `TurnResult` → WIT `turn-result`. `budget` is currently unused beyond documenting
/// the seam — `max-effects`/`max-patch-bytes` capping is real, mechanical follow-up work (design-
/// abi.md §4's "capped by `max-effects`, overflow carries over") not yet wired into this wave.
///
/// 👥️ M2 (ticket 26/08/17 `design-unified.md`): `presence` is now real — `kernel::TurnResult`
/// gained the matching field this doc used to say it lacked (see `poll`'s own body for the
/// `PresenceHub` that fills it). Marshaled through the SAME `presence-update.peer: pack` WIT field
/// the schema already declares — that field is opaque `pack` bytes at the WIT boundary already, so
/// no STRUCTURAL wit change is needed to repoint what it carries: `wit-flip`'s doc comment there
/// still names the OLD replication `PresencePeer` payload; this packet's report carries the exact
/// (doc-comment-only, plus a field rename for clarity) WIT diff as a registrar lease-request.
fn wit_retained_grant_to_kernel(grant:semio_plugin_abi::wasip2::exports::semio::framework::reactor::RetainedGrant)->Result<semio_framework_value::RetainedCloneGrant,semio_framework::Fault>{let extent=|value|usize::try_from(value).map_err(|_|staging_fault("original policy wire extent exceeds native address space"));Ok(semio_framework_value::RetainedCloneGrant{maximum_items:extent(grant.maximum_items)?,maximum_copy_bytes:extent(grant.maximum_copy_bytes)?,maximum_capacity_bytes:extent(grant.maximum_capacity_bytes)?,maximum_release_bytes:extent(grant.maximum_release_bytes)?,maximum_depth:extent(grant.maximum_depth)?})}
fn wit_retained_input_to_kernel(input:semio_plugin_abi::wasip2::exports::semio::framework::reactor::RetainedTurnInput)->Result<semio_framework::kernel::RetainedTurnInput,semio_framework::Fault>{let extent=|value:u64|usize::try_from(value).map_err(|_|staging_fault("original retained wire extent exceeds native address space"));let grant=input.grant;let input=semio_framework::kernel::RetainedTurnInput{operation:input.operation,generation:input.generation,epoch:input.epoch,work:semio_framework_actor::OriginalActorTurnWork{clock_binding:input.work.clock_binding,absolute_deadline_us:input.work.absolute_deadline_us,fuel:input.work.fuel},grant:semio_framework_value::RetainedCloneGrant{maximum_items:extent(grant.maximum_items)?,maximum_copy_bytes:extent(grant.maximum_copy_bytes)?,maximum_capacity_bytes:extent(grant.maximum_capacity_bytes)?,maximum_release_bytes:extent(grant.maximum_release_bytes)?,maximum_depth:extent(grant.maximum_depth)?}};input.validate().map_err(|error|semio_framework_diagnostic::FaultFrom::to_fault(&error))?;Ok(input)}
fn kernel_retained_grant_to_wit(grant:semio_framework_value::RetainedCloneGrant)->semio_plugin_abi::wasip2::exports::semio::framework::reactor::RetainedGrant{use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;wit::RetainedGrant{maximum_items:grant.maximum_items as u64,maximum_copy_bytes:grant.maximum_copy_bytes as u64,maximum_capacity_bytes:grant.maximum_capacity_bytes as u64,maximum_release_bytes:grant.maximum_release_bytes as u64,maximum_depth:grant.maximum_depth as u64}}
fn kernel_retained_receipt_to_wit(receipt:semio_framework::kernel::RetainedTurnReceipt)->semio_plugin_abi::wasip2::exports::semio::framework::reactor::RetainedTurnReceipt{use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;wit::RetainedTurnReceipt{input:wit::RetainedTurnInput{operation:receipt.input.operation,generation:receipt.input.generation,epoch:receipt.input.epoch,work:wit::OriginalActorTurnWork{clock_binding:receipt.input.work.clock_binding,absolute_deadline_us:receipt.input.work.absolute_deadline_us,fuel:receipt.input.work.fuel},grant:kernel_retained_grant_to_wit(receipt.input.grant)},spent:wit::RetainedProgress{copied_items:receipt.spent.copied_items as u64,copied_bytes:receipt.spent.copied_bytes as u64,retained_capacity_bytes:receipt.spent.retained_capacity_bytes as u64,released_bytes:receipt.spent.released_bytes as u64},work_units_spent:receipt.work_units_spent,remaining:kernel_retained_grant_to_wit(receipt.remaining),remaining_fuel:receipt.remaining_fuel}}

fn kernel_turn_result_to_wit(
    result: &semio_framework::kernel::TurnResult,
    _budget: semio_plugin_abi::wasip2::exports::semio::framework::reactor::Budget,
) -> Result<semio_plugin_abi::wasip2::exports::semio::framework::reactor::TurnResult, semio_framework::Fault> {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;
    Ok(wit::TurnResult {
        retained_receipt:kernel_retained_receipt_to_wit(result.retained_receipt),
        ui_patches: result.ui_patches.iter().map(kernel_ui_patch_to_wit).collect(),
        effects: result.effects.iter().map(|effect| match effect {
            Effect::ClipboardWrite { fragment } => Ok(kernel_clipboard_write_to_wit(fragment)),
            _ => kernel_effect_to_wit(effect.clone()),
        }).collect::<Result<Vec<_>, _>>()?,
        presence: result.presence.iter().map(kernel_presence_update_to_wit).collect(),
        next_wake: result.next_wake,
        status: match &result.status {
            TurnStatus::Idle => wit::TurnStatus::Idle,
            TurnStatus::MoreWork => wit::TurnStatus::MoreWork,
            TurnStatus::CheckpointReady { checkpoint } => wit::TurnStatus::CheckpointReady(wit::JobCheckpoint { state: checkpoint.state.clone(), applied_progress: checkpoint.applied_progress }),
            TurnStatus::Faulted(bytes) => wit::TurnStatus::Faulted(bytes.clone()),
        },
        fuel_used: result.fuel_used,
        command_ingress: kernel_command_ingress_to_wit(result.command_ingress.clone()),
        cold_pair_ingress: kernel_cold_pair_ingress_to_wit(result.cold_pair_ingress.clone()),
        lifecycle_receipt: result.lifecycle_receipt.map(kernel_lifecycle_receipt_to_wit),
        ui_patch_receipt: result.ui_patch_receipt.map(kernel_patch_receipt_to_wit),
    })
}

/// 👥️ M2: pack-encodes a whole `ui_contract::PresenceUpdate` into the WIT `presence-update.update`
/// field — same `pack_wit_field` helper every `patch-op` variant already uses, since a
/// render-plane presence update is exactly as opaque to the WIT boundary as a patch op's payload.
fn kernel_presence_update_to_wit(update: &ui_contract::PresenceUpdate) -> semio_plugin_abi::wasip2::exports::semio::framework::reactor::PresenceUpdate {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;
    wit::PresenceUpdate { update: pack_wit_field(&update) }
}

fn kernel_ui_patch_to_wit(patch: &UiPatch) -> semio_plugin_abi::wasip2::exports::semio::framework::reactor::UiPatch {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;
    let (instance, surface) = patch.surface.0.split_once(':').unwrap_or(("0", patch.surface.0.as_str()));
    wit::UiPatch {
        surface: wit_ui::SurfaceRef { instance: instance.parse().unwrap_or(0), surface: surface.to_owned() },
        revision: patch.revision.0,
        base_revision: patch.base_revision.0,
        ops: patch.ops.iter().map(kernel_patch_op_to_wit).collect(),
    }
}

/// 🩹️ Wire payload for `patch-set-activity`'s `activity: pack` field. `component.wit`'s
/// `patch-set-activity` (`wit-flip`, 26/08/20) carries only `activity: pack`, with no sibling
/// `disabled: bool`, while the contract crate's own `UiPatchOp::SetActivity` carries `disabled` as a
/// peer field (`🧬️contract/🦀️document.rs:148`) — a real WIT/contract mismatch, flagged rather than
/// silently resolved by `📓️terra-wit-flip-report.md`'s decisions section, and resolved HERE (the
/// first packet to actually encode this op) by folding `disabled` into the packed payload instead of
/// dropping it. A future packet editing `component.wit` may add a `disabled: bool` field there
/// instead, at which point this wrapper — and its symmetric decode on the host side — goes away.
/// 🌉️ `serde::Serialize` only — no `ToValue` derive: `pack_wit_field` bridges through
/// `serde_json` now (`ui_contract::Activity` has no `ToValue` of its own), so this payload
/// never needs one either.
#[doc(hidden)]
#[derive(serde::Serialize)]
pub struct ActivityPatchPayload<'a> {
    pub activity: &'a ui_contract::Activity,
    pub disabled: bool,
}

fn kernel_patch_op_to_wit(op: &UiPatchOp) -> wit_ui::PatchOp {
    match op {
        UiPatchOp::Upsert(record) => wit_ui::PatchOp::Upsert(wit_ui::PatchUpsert { node: pack_wit_field(&record) }),
        UiPatchOp::SetComponent { id, component } => wit_ui::PatchOp::SetComponent(wit_ui::PatchSetComponent { node: id.0, component: pack_wit_field(&component) }),
        UiPatchOp::SetLayout { id, layout } => wit_ui::PatchOp::SetLayout(wit_ui::PatchSetLayout { node: id.0, layout: pack_wit_field(&layout) }),
        UiPatchOp::SetActivity { id, activity, disabled } => wit_ui::PatchOp::SetActivity(wit_ui::PatchSetActivity { node: id.0, activity: pack_wit_field(&ActivityPatchPayload { activity, disabled: *disabled }) }),
        UiPatchOp::SetChildren { id, children } => wit_ui::PatchOp::SetChildren(wit_ui::PatchSetChildren { node: id.0, children: children.iter().map(|child| child.0).collect() }),
        UiPatchOp::SetStyle { id, style } => wit_ui::PatchOp::SetStyle(wit_ui::PatchSetStyle { node: id.0, style: pack_wit_field(&style) }),
        UiPatchOp::SetAccessibility { id, accessibility } => wit_ui::PatchOp::SetAccessibility(wit_ui::PatchSetAccessibility { node: id.0, accessibility: pack_wit_field(&accessibility) }),
        UiPatchOp::SetBindings { id, bindings } => wit_ui::PatchOp::SetBindings(wit_ui::PatchSetBindings { node: id.0, bindings: pack_wit_field(&bindings) }),
        UiPatchOp::SetMenu { id, menu } => wit_ui::PatchOp::SetMenu(wit_ui::PatchSetMenu { node: id.0, menu: pack_wit_field(&menu) }),
        UiPatchOp::Remove { id } => wit_ui::PatchOp::Remove(id.0),
        UiPatchOp::SetRoot { id } => wit_ui::PatchOp::SetRoot(id.0),
    }
}

/// 📋️ Encodes the original clipboard fragment directly from the turn’s borrowed effect.
fn kernel_clipboard_write_to_wit(fragment: &semio_framework::kernel::ClipboardFragment) -> semio_plugin_abi::wasip2::exports::semio::framework::reactor::Effect {
    semio_plugin_abi::wasip2::exports::semio::framework::reactor::Effect::ClipboardWrite(
        wit_effects::ClipboardWriteEffect { fragment: pack_wit_field(fragment) },
    )
}

/// 🔀️ kernel `Effect` → WIT `effect`. Field-for-field per `📓️design-abi.md` §2's table; complex
/// Rust-only field types (`WindowKindId`, `DslValue`, `MediaType`, `ClipboardFragment`, ...) are
/// wire-encoded through the SAME `store::pack_rt::encode_wire_value`/`semio_framework_value::ToValue::to_value` idiom
/// every existing host boundary in this crate already uses.
///
/// 🚫️async: E5 executor bridge — `store::pack_rt::encode_wire_value` is genuinely `async fn`
/// (out of this packet's `path_scope`, `🏪️store/**`), but every caller in this match below is
/// itself sync (R9: `kernel_effect_to_wit`'s only consumer is the WIT-fixed sync `world actor`
/// boundary, no suspension point of its own) — `resolve_ready` is safe here because `world
/// actor` imports no `host-async`, so this store call never has anything real to suspend on.
fn kernel_effect_to_wit(effect: Effect) -> Result<semio_plugin_abi::wasip2::exports::semio::framework::reactor::Effect, semio_framework::Fault> {
    use semio_plugin_abi::wasip2::exports::semio::framework::reactor as wit;
    fn origin_number(value: &str) -> Result<u64, semio_framework::Fault> {
        if value.is_empty() || value.len() > 1 && value.starts_with('0') || !value.bytes().all(|byte| byte.is_ascii_digit()) { return Err(staging_fault("noncanonical typed effect origin")); }
        value.parse().map_err(|_| staging_fault("typed effect origin exceeds u64"))
    }
    Ok(match effect {
        Effect::OpenWindow { req, kind, params } => wit::Effect::OpenWindow(wit_effects::OpenWindowEffect { req: req.0, params: wit_effects::OpenWindowParams { kind: kind.0, params: pack_wit_field(&params) } }),
        Effect::CloseWindow { window } => wit::Effect::CloseWindow(wit_effects::CloseWindowEffect { window: window.0.to_string() }),
        Effect::Notify { message } => wit::Effect::Notify(wit_effects::NotifyEffect { message }),
        Effect::ClipboardWrite { fragment } => kernel_clipboard_write_to_wit(&fragment),
        Effect::RequestSync => wit::Effect::RequestSync,
        Effect::Navigate { uri } => wit::Effect::Navigate(wit_effects::NavigateEffect { uri }),
        Effect::LoadDocument { pack: doc_pack, spr } => wit::Effect::LoadDocument(wit_effects::LoadDocumentEffect { doc_pack, spr }),
        Effect::LoadOperationDocument { pack: doc_pack, spr, origin } => wit::Effect::LoadOperationDocument(wit_effects::LoadOperationDocumentEffect { doc_pack, spr, origin: wit_effects::TypedOperationResultToken { receiver: origin.receiver, operation: origin_number(&origin.operation)?, generation: origin_number(&origin.generation)?, sequence: origin.sequence, attempt: origin.attempt } }),
        Effect::OpenExternalUrl { url } => wit::Effect::OpenExternalUrl(wit_effects::OpenExternalUrlEffect { url }),
        Effect::SetPanel { panel_json } => wit::Effect::SetPanel(wit_effects::SetPanelEffect { panel_json }),
        Effect::DownloadMediaExport { filename, mime_type, data, encoding } => wit::Effect::DownloadMediaExport(wit_effects::DownloadMediaExportEffect { filename, mime_type, data, encoding }),
        Effect::IconRenderExport { items } => wit::Effect::IconRenderExport(wit_effects::IconRenderExportEffect { items: pack_wit_field(&items) }),
        Effect::VideoRenderExport { filename, program } => wit::Effect::VideoRenderExport(wit_effects::VideoRenderExportEffect { filename, program: pack_wit_field(&program) }),
        Effect::RequestFileOpen { req, accept, read_as, import_action, args, multiple, max_file_bytes } => {
            wit::Effect::RequestFileOpen(wit_effects::RequestFileOpenEffect { req: req.0, params: wit_effects::RequestFileOpenParams { accept, read_as, multiple, import_action, args: args.map(|value| pack_wit_field(&value)), max_file_bytes } })
        }
        Effect::RequestMediaFrames { req, accept, frame_action, done_action, fallback_action, sample_stride, max_frames, max_long_edge_px, fps_hint, payload, args } => wit::Effect::RequestMediaFrames(wit_effects::RequestMediaFramesEffect {
            req: req.0,
            params: wit_effects::RequestMediaFramesParams { accept, frame_action, done_action, fallback_action, sample_stride, max_frames, max_long_edge_px, fps_hint, payload, args: args.map(|value| pack_wit_field(&value)) },
        }),
        Effect::SpawnPluginInstance { req, plugin_id, app_id, os_instance_id, label, document_json } => {
            wit::Effect::SpawnPluginInstance(wit_effects::SpawnPluginInstanceEffect { req: req.0, params: wit_effects::SpawnPluginInstanceParams { plugin_id, app_id, os_instance_id, label, artifact_json: document_json } })
        }
        Effect::OpenPluginInstance { plugin_id, app_id, os_instance_id, document } => wit::Effect::OpenPluginInstance(wit_effects::OpenPluginInstanceEffect {
            plugin_id, app_id, os_instance_id,
            document: document.map(|target| wit_effects::PluginDocumentTarget { document_id: target.document_id, schema: target.schema, space_id: target.space_id }),
        }),
        Effect::SetActiveUtility { window_id, utility_id } => wit::Effect::SetActiveUtility(wit_effects::SetActiveUtilityEffect { window_id, utility_id }),
        Effect::SetActiveTool { tool_id } => wit::Effect::SetActiveTool(wit_effects::SetActiveToolEffect { tool_id }),
        Effect::OpenDialog { req, dialog_id, args } => wit::Effect::OpenDialog(wit_effects::OpenDialogEffect { req: req.0, params: wit_effects::OpenDialogParams { dialog_id, args: args.map(|value| pack_wit_field(&value)) } }),
        Effect::DispatchAction { req, action, args, delay_ms } => wit::Effect::DispatchAction(wit_effects::DispatchActionEffect { req: req.0, params: wit_effects::DispatchActionParams { action, args: args.map(|value| pack_wit_field(&value)), delay_ms } }),
        Effect::ReplayShellCommand { action_id, args } => wit::Effect::ReplayShellCommand(wit_effects::ReplayShellCommandEffect { action_id, args: args.map(|value| pack_wit_field(&value)) }),
        Effect::InvokeExtension { req, extension_id, capability, request_json, .. } => {
            wit::Effect::InvokeExtension(wit_effects::InvokeExtensionEffect { req: req.0, params: wit_effects::InvokeExtensionParams { extension_id, capability, payload: request_json.into_bytes() } })
        }
        Effect::SendMessage { target, payload, origin } => wit::Effect::SendMessage(wit_effects::SendMessageEffect { target: kernel_endpoint_to_wit(target), payload, origin: origin.map(|origin| wit_effects::BackboneEffectOrigin { operation: origin.operation, admission_generation: origin.admission_generation, disposition: match origin.disposition { semio_framework::kernel::BackboneEffectDisposition::Message => wit_effects::BackboneEffectDisposition::Message, semio_framework::kernel::BackboneEffectDisposition::Drained => wit_effects::BackboneEffectDisposition::Drained } }) }),
        Effect::PublishEvent { topic, payload } => wit::Effect::PublishEvent(wit_effects::PublishEventEffect { topic, payload }),
        Effect::BlobWrite { req, media_type, bytes } => wit::Effect::BlobWrite(wit_effects::BlobWriteEffect { req: req.0, params: wit_effects::BlobWriteParams { media_type: pack_wit_field(&media_type), bytes } }),
        Effect::BlobLoad { req, hash } => wit::Effect::BlobLoad(wit_effects::BlobLoadEffect { req: req.0, params: wit_effects::BlobLoadParams { hash } }),
        Effect::HttpRequest { req, method, url, headers, body, stream } => wit::Effect::HttpRequest(wit_effects::HttpRequestEffect { req: req.0, params: wit_effects::HttpParams { method, url, headers, body, streaming: stream } }),
        Effect::DocumentRead { req, doc, lane } => wit::Effect::ArtifactRead(wit_effects::ArtifactReadEffect { req: req.0, params: wit_effects::ArtifactReadParams { doc: doc.0.to_string(), lane } }),
        Effect::DocumentWrite { req, doc, lane, ops } => wit::Effect::ArtifactWrite(wit_effects::ArtifactWriteEffect { req: req.0, params: wit_effects::ArtifactWriteParams { doc: doc.0.to_string(), lane, ops } }),
        Effect::LinkResolve { req, link } => wit::Effect::LinkResolve(wit_effects::LinkResolveEffect { req: req.0, link: link.into_bytes() }),
        Effect::CurrentByteRange { req, operation, generation, revision, url, offset, length } => wit::Effect::CurrentByteRange(wit_effects::CurrentByteRangeEffect { req: req.0, operation, generation, revision: revision.to_vec(), url, offset, length }),
        Effect::HostRequestCompletionAck { req, accepted } => wit::Effect::HostRequestCompletionAck(wit_effects::HostRequestCompletionAckEffect { req: req.0, accepted }),
        Effect::DocumentOriginalOpen { req, document_id, link, expected_hash } => wit::Effect::DocumentOriginalOpen(wit_effects::DocumentOriginalOpenEffect {req:req.0,document_id,link,expected_hash}),
        Effect::DocumentOriginalPoll { req, owner } => wit::Effect::DocumentOriginalPoll(wit_effects::DocumentOriginalPollEffect {req:req.0,owner}),
        Effect::DocumentOriginalRead { req, owner, offset, length } => wit::Effect::DocumentOriginalRead(wit_effects::DocumentOriginalReadEffect {req:req.0,owner,offset,length}),
        Effect::DocumentOriginalClose { req, owner } => wit::Effect::DocumentOriginalClose(wit_effects::DocumentOriginalCloseEffect {req:req.0,owner}),
        Effect::DocumentOriginalAbandon { req, open_req } => wit::Effect::DocumentOriginalAbandon(wit_effects::DocumentOriginalAbandonEffect { req: req.0, open_req: open_req.0 }),
        Effect::DocumentOriginalUploadOpen { req, document_id, length, media_type } => wit::Effect::DocumentOriginalUploadOpen(wit_effects::DocumentOriginalUploadOpenEffect {req:req.0,document_id,length,media_type}),
        Effect::DocumentOriginalUploadPoll { req, owner } => wit::Effect::DocumentOriginalUploadPoll(wit_effects::DocumentOriginalUploadPollEffect {req:req.0,owner}),
        Effect::DocumentOriginalUploadPage { req, owner, offset, bytes } => wit::Effect::DocumentOriginalUploadPage(wit_effects::DocumentOriginalUploadPageEffect {req:req.0,owner,offset,bytes}),
        Effect::DocumentOriginalUploadCommit { req, owner } => wit::Effect::DocumentOriginalUploadCommit(wit_effects::DocumentOriginalUploadCommitEffect {req:req.0,owner}),
        Effect::DocumentOriginalUploadCancel { req, owner } => wit::Effect::DocumentOriginalUploadCancel(wit_effects::DocumentOriginalUploadCancelEffect {req:req.0,owner}),
        Effect::RegistryQuery { req, kind, filter } => wit::Effect::RegistryQuery(wit_effects::RegistryQueryEffect { req: req.0, params: wit_effects::RegistryQueryParams { kind, filter: filter.map(|value| pack_wit_field(&value)).unwrap_or_default() } }),
        Effect::IoCompose { req, key, sources } => wit::Effect::IoCompose(wit_effects::IoComposeEffect { req: req.0, params: wit_effects::IoComposeParams { key: key.into_bytes(), sources: pack_wit_field(&sources) } }),
        Effect::IoRun { req, source, target, payload } => wit::Effect::IoRun(wit_effects::IoRunEffect { req: req.0, params: wit_effects::IoRunParams { source, target, payload } }),
        Effect::CacheDerive { req, engine_id, input } => wit::Effect::CacheDerive(wit_effects::CacheDeriveEffect { req: req.0, params: wit_effects::CacheDeriveParams { engine_id, input } }),
        Effect::CacheRead { req, engine_id, key } => wit::Effect::CacheRead(wit_effects::CacheReadEffect { req: req.0, params: wit_effects::CacheReadParams { engine_id, key: key.into_bytes() } }),
        Effect::SetTimer { id, after_ms, repeat } => {
            if !ARMED_TIMERS.with(|timers| timers.borrow().contains(id)) {
                return Err(semio_framework::Fault::new(
                    semio_framework::FaultOrigin::Framework,
                    semio_framework::FaultCode::new("plugin.timer-owner-missing"),
                    "timer effect reached the WIT boundary without exact pre-admitted instance ownership",
                ));
            }
            wit::Effect::SetTimer(wit_effects::SetTimerEffect { id, after_ms: after_ms as u32, repeat })
        }
        Effect::SpawnJob { job, kind, input, placement } => wit::Effect::SpawnJob(wit_effects::SpawnJobEffect { job, kind, input, placement: kernel_placement_to_wit(placement) }),
        Effect::CancelJob { job } => wit::Effect::CancelJob(wit_effects::CancelJobEffect { job }),
        Effect::Respond { req, result } => wit::Effect::Respond(wit_effects::RespondEffect { req: req.0, outcome: kernel_outcome_to_wit_respond(result) }),
        Effect::StorageRead { req, key } => wit::Effect::StorageRead(wit_effects::StorageReadEffect { req: req.0, params: wit_effects::StorageReadParams { key } }),
        Effect::StorageWrite { req, key, bytes } => wit::Effect::StorageWrite(wit_effects::StorageWriteEffect { req: req.0, params: wit_effects::StorageWriteParams { key, value: bytes } }),
        Effect::StorageDelete { req, key } => wit::Effect::StorageDelete(wit_effects::StorageDeleteEffect { req: req.0, params: wit_effects::StorageDeleteParams { key } }),
        Effect::RequestCapability { req, capability } => wit::Effect::RequestCapability(wit_effects::RequestCapabilityEffect {
            req: req.0,
            params: wit_effects::RequestCapabilityParams { id: capability.id.0, scope: capability.scope, reason: capability.reason, optional: capability.optional },
        }),
        Effect::ReleaseCapability { id } => wit::Effect::ReleaseCapability(wit_effects::ReleaseCapabilityEffect { id: id.0 }),
        Effect::Subscribe { topic } => wit::Effect::Subscribe(wit_effects::SubscribeEffect { topic }),
        Effect::Unsubscribe { topic } => wit::Effect::Unsubscribe(wit_effects::SubscribeEffect { topic }),
        Effect::RequestServiceOperation { owner, service_id, action, payload } => {
            wit::Effect::RequestServiceOperation(wit_effects::RequestServiceOperationEffect { owner, service_id, action, payload: store::pack_rt::encode_wire_value(&payload) })
        }
    })
}

fn kernel_endpoint_to_wit(endpoint: MessageEndpoint) -> wit_types::MessageEndpoint {
    match endpoint {
        MessageEndpoint::Shell { instance } => wit_types::MessageEndpoint::Shell(instance.0.parse().unwrap_or(0)),
        MessageEndpoint::Backbone { uri } => wit_types::MessageEndpoint::Backbone(uri),
        MessageEndpoint::PluginInstance { id } => wit_types::MessageEndpoint::PluginInstance(id.0.parse().unwrap_or(0)),
        MessageEndpoint::Extension { id } => wit_types::MessageEndpoint::Extension(id),
        MessageEndpoint::Topic { name } => wit_types::MessageEndpoint::Topic(name),
    }
}

fn kernel_placement_to_wit(placement: semio_framework::kernel::JobPlacement) -> wit_effects::JobPlacement {
    match placement {
        semio_framework::kernel::JobPlacement::Inline => wit_effects::JobPlacement::Inline,
        semio_framework::kernel::JobPlacement::Isolated => wit_effects::JobPlacement::Isolated,
        semio_framework::kernel::JobPlacement::Exclusive => wit_effects::JobPlacement::Exclusive,
    }
}

fn kernel_outcome_to_wit_respond(result: RequestOutcome) -> wit_effects::RespondResult {
    match result {
        RequestOutcome::Ok(bytes) => wit_effects::RespondResult::Ok(bytes),
        RequestOutcome::Err(bytes) => wit_effects::RespondResult::Fault(bytes),
    }
}
