//! 🎬️ Drives one download work like its retained job does: queue, steps, publication and close, with every owner returned and a new actor epoch in every turn.

use crate::{Iso16757Command, Iso16757PlayApp};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalTurnPrimary};
use semio_framework_value::{RetainedCloneGrant, ValueRefusalKind};
use semio_os_kernel::os_store::{SnapshotReadRegistryHandle, snapshot_read::SnapshotRead};
use semio_plugin::{AppOperationContext, EditorApp, HistoryView, NoConfig, app::ArtifactOutputChunks};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandSnapshotRead, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use std::{cell::RefCell, sync::Arc};

pub(crate) const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 4096 };
/// ⏱️ One small turn.
pub(crate) const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 17, maximum_release_bytes: 1 << 17, maximum_depth: 128 };

const FIRST_EPOCH: u64 = 1;

/// 🧾️ One command on one document, with the tool's own contract, the turn grant and the disturbance of the case.
pub(crate) struct Case<'a> {
    pub(crate) id: &'a str,
    pub(crate) document: Iso16757Snapshot,
    pub(crate) command: Iso16757Command,
    pub(crate) turn: RetainedCloneGrant,
    pub(crate) contract: semio_framework::ToolExecutionContract,
    pub(crate) foreign_revision: bool,
    pub(crate) cancel_after: Option<u64>,
    /// 🕰️ The step that runs under the first epoch again, as no actor ever does.
    pub(crate) stale_at: Option<u64>,
}

/// 🏁️ How the work ended.
#[derive(Debug, PartialEq)]
pub(crate) enum Outcome { File { name: String, mime: String, bytes: Vec<u8> }, Refused(String), Cancelled }

impl Outcome {
    /// 🏷️ The word a case table uses for this ending.
    pub(crate) fn label(&self) -> &str {
        match self { Self::File { .. } => "download", Self::Refused(code) => code, Self::Cancelled => "cancelled" }
    }
}

pub(crate) fn run(case: Case<'_>, mut work: impl ArtifactCommandWork<EditorApp<Iso16757PlayApp>>) -> Outcome {
    let Case { id, document, command, turn, contract, foreign_revision, cancel_after, stale_at } = case;
    let root = Arc::new(document);
    let (generation, revision, number) = (7, [3; 32], 16757);
    let registry = SnapshotReadRegistryHandle::new();
    assert!(registry.publish_authority(generation, revision));
    let lease = registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_| panic!("{id}: snapshot issue"));
    let read = SnapshotRead::new_captured(Arc::clone(&root), lease, generation, revision);
    let (_, slot, issuance) = read.lease_identity().expect("lease");
    let holder = RefCell::new(Some(read));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(number), Generation(1), STOCK, || Some(1), u64::MAX, 1 << 25);
    let mut epoch = FIRST_EPOCH;
    caller.bind_source_epoch(epoch);
    let binding = caller.turn(turn, |cx| Ok(semio_framework_action_bus::OriginalToolSourceBinding::borrow(cx))).expect("binding");
    let operation = AppOperationContext {
        app_instance_id: 1, parent_document_id: String::new(), operation_id: number, generation,
        canonical_base_revision: if foreign_revision { [4; 32] } else { revision }, retained: turn, authoring_seed: String::new(),
    };
    let (history, config, interaction, hover) = (HistoryView::empty(), NoConfig::default(), Default::default(), Default::default());
    let input = ArtifactCommandInputs::<EditorApp<Iso16757PlayApp>> {
        command: &command, snapshot: &root, snapshot_owner: None,
        snapshot_read: ArtifactCommandSnapshotRead { original: Some(&holder), operation: &operation, source: Some(binding) },
        config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation,
    };
    assert_eq!(work.extent(&command, &root, &interaction, None), Some(1), "{id}");
    let mut queue = None;
    assert!(caller.turn(STOCK, |cx| ArtifactOutputChunks::original_birth_admit(contract.max_output_bytes, &mut queue, cx)).expect("queue"));
    assert!(caller.turn(turn, |cx| work.receive_original_output_chunks(&mut queue, cx)).expect("received queue"));
    assert!(queue.is_none(), "{id}");
    let mut outcome = None;
    for number in 0..100_000_u64 {
        if cancel_after == Some(number) { caller.cancel().cancel_now(); }
        epoch += 1;
        caller.bind_source_epoch(if stale_at == Some(number) { FIRST_EPOCH } else { epoch });
        let demand = work.work_demands(&input, turn.maximum_copy_bytes).expect("demand");
        assert!(semio_framework_job::retained_work::RetainedWorkBudget::new(turn).can_enter(demand), "{id}: {demand:?}");
        let mut step = None;
        caller.turn(turn, |cx| cx.with_original_work_loan(contract.max_work_units_per_step, u64::MAX, |cx| { step = Some(work.step(&input, cx)); Ok(()) })).expect("funded turn");
        match step.expect("one step") {
            Ok(ArtifactCommandWorkStep::Progress { .. } | ArtifactCommandWorkStep::Pending { .. }) => {}
            Ok(ArtifactCommandWorkStep::CompleteDownload { download, .. }) => {
                let mut bytes = Vec::new();
                while let Some(page) = download.chunks.take_chunk().expect("page") { bytes.extend(page); }
                outcome = Some(Outcome::File { name: download.filename.clone(), mime: download.mime_type.clone(), bytes });
            }
            Ok(_) => panic!("{id}: the work only downloads"),
            Err(failure) => outcome = Some(match failure.primary {
                OriginalTurnPrimary::Fault(fault) => Outcome::Refused(fault.code.0.clone()),
                OriginalTurnPrimary::Value(error) if error.kind == ValueRefusalKind::Canceled => Outcome::Cancelled,
                _ => panic!("{id}: a refusal carries a code"),
            }),
        }
        if outcome.is_some() { break; }
    }
    work.begin_close();
    for _ in 0..(1 << 18) {
        if work.terminal_is_empty() { break; }
        epoch += 1;
        caller.bind_source_epoch(epoch);
        caller.retirement_turn(STOCK, |cx| work.close_step(cx).map(|_| ())).expect("funded close");
    }
    assert!(work.terminal_is_empty(), "{id}");
    drop(work);
    assert!(holder.into_inner().expect("held read").return_to_registry());
    if registry.has_returned() { drop(registry.try_take(slot, issuance).expect("returned lease")); }
    assert!(registry.terminal_is_empty());
    caller.retire(STOCK);
    outcome.unwrap_or_else(|| panic!("{id}: the download never ended"))
}
