//! 📇️ Restock laws: the resumable job reaches the same catalogue as the whole merge, reports monotone progress per module and, cancelled after its first checkpoint, publishes nothing.

use crate::{CurationSnapshot, ObjectKind};
use crate::schema::available_modules;
use crate::editor::sourcing::config::SourcingCurationConfig;
use crate::editor::sourcing::SourcingCurationCommand;
use crate::editor::sourcing::commands::stock_from_catalogue::{self, StockFromCatalogue, StockRun};
use crate::editor::sourcing::{STOCK_CHECKPOINT_BYTES, StockFromCatalogueWork};
use crate::editor_unit_tests::context::{dispatch_meta, new_app, settle, SourcingTestApp};
use crate::standards::v1::subsets::any::io::text::snapshot::{default_document, empty_document, sourcing_modules};
use semio_framework::kernel::Effect;
use semio_plugin::retained_command::ArtifactCommandWork;
use semio_plugin::{ArtifactView, ConfigView, EditorApp, HistoryView, PluginApp};
use semio_plugin::app::TypedOperationResultLane;
use semio_plugin::artifact_app_laws as laws;
use std::collections::HashSet;

type Work = StockFromCatalogueWork;
type App = EditorApp<crate::editor::sourcing::SourcingCurationApp>;

fn whole_merge(document: &CurationSnapshot, contributions_json: &str) -> CurationSnapshot {
    let mut stock = crate::stock_of(document);
    let existing: HashSet<String> = stock.iter().map(|kind| kind.id.clone()).collect();
    for module in available_modules(sourcing_modules(contributions_json)) {
        stock.extend(module.kinds.into_iter().filter(|kind: &ObjectKind| !existing.contains(&kind.id)));
    }
    crate::curation_snapshot_from_stock(&stock, document.curated.clone())
}

fn through_handle(document: &CurationSnapshot) -> CurationSnapshot {
    let history = HistoryView::empty();
    let config = SourcingCurationConfig::default();
    let emit = stock_from_catalogue::handle(&StockFromCatalogue {}, &ArtifactView::new(document, &history), &ConfigView { snapshot: &config, window: None }).expect("handle");
    let Some(Effect::LoadDocument { pack, .. }) = emit.effects.first() else { panic!("a LoadDocument effect") };
    <CurationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).expect("decode restocked pack")
}

fn loaded(effects: &[Effect]) -> Option<CurationSnapshot> {
    effects.iter().find_map(|effect| match effect {
        Effect::LoadDocument { pack, .. } => Some(<CurationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).expect("decode restocked pack")),
        _ => None,
    })
}

/// ⚖️ LAW (a): run to completion, one module per step, the restock equals the whole merge it replaced, on an empty and on a stocked document.
#[test]
fn restock_run_to_completion_equals_the_whole_catalogue_merge() {
    for document in [empty_document(), default_document()] {
        let expected = whole_merge(&document, "[]");
        let mut run = StockRun::begin(&document, "[]");
        let total = run.total();
        assert!(total > 0, "the built-in catalogue installs modules");
        let mut seen = vec![run.done()];
        while run.advance() {
            seen.push(run.done());
        }
        assert_eq!(seen, (0..=total).collect::<Vec<_>>(), "exactly one module per step");
        assert_eq!(run.finish(&document), expected);
        assert_eq!(through_handle(&document), expected, "the whole-run command handler is the same run");
    }
}

/// ⚖️ LAW (c): the job's steps count up one at a time, its `done` never goes down, and it completes with the same document after `modules + 2` steps.
#[test]
fn restock_work_reports_monotone_progress_and_completes_with_the_same_document() {
    let document = empty_document();
    let mut work = Work::new();
    let mut steps = Vec::new();
    let mut done = Vec::new();
    let finished = loop {
        let result = work.advance(&document, "[]");
        steps.push(work.steps());
        if let Some(document) = result {
            break document;
        }
        done.push(work.done());
        assert!(steps.len() < 1_000, "the restock terminates");
    };
    let total = StockRun::begin(&document, "[]").total();
    assert_eq!(steps, (1..=total as u32 + 2).collect::<Vec<_>>(), "read, one step per module, publish");
    assert!(done.windows(2).all(|pair| pair[0] <= pair[1]), "progress never goes backwards: {done:?}");
    assert_eq!(done.last(), Some(&total), "every module is merged before the publish step");
    assert_eq!(finished, whole_merge(&document, "[]"));
}

/// ⚖️ LAW: the checkpoint is the exact step count, it restores only into an unstarted work and refuses foreign or truncated bytes.
#[test]
fn restock_checkpoint_round_trips_and_refuses_foreign_bytes() {
    let document = empty_document();
    let mut work = Work::new();
    for _ in 0..3 {
        assert!(work.advance(&document, "[]").is_none());
    }
    let bytes: Vec<u8> = (0..STOCK_CHECKPOINT_BYTES).map(|index| <Work as ArtifactCommandWork<App>>::checkpoint_byte(&work, index).expect("checkpoint byte")).collect();
    assert_eq!(<Work as ArtifactCommandWork<App>>::checkpoint_byte(&work, STOCK_CHECKPOINT_BYTES), None);
    let mut restored = Work::new();
    <Work as ArtifactCommandWork<App>>::restore(&mut restored, &bytes).expect("exact checkpoint restores");
    assert!(<Work as ArtifactCommandWork<App>>::restore(&mut restored, &bytes).is_ok(), "an unstarted work may be restored again");
    let mut started = Work::new();
    started.advance(&document, "[]");
    assert!(<Work as ArtifactCommandWork<App>>::restore(&mut started, &bytes).is_err(), "a started work cannot adopt a checkpoint");
    assert!(<Work as ArtifactCommandWork<App>>::restore(&mut Work::new(), &bytes[..STOCK_CHECKPOINT_BYTES - 1]).is_err());
    let mut foreign = bytes.clone();
    foreign[0] ^= 0xff;
    assert!(<Work as ArtifactCommandWork<App>>::restore(&mut Work::new(), &foreign).is_err());
    let mut absurd = bytes;
    absurd[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(<Work as ArtifactCommandWork<App>>::restore(&mut Work::new(), &absurd).is_err());
}

thread_local! {
    static FRESH_GRANT: std::cell::OnceCell<semio_plugin::__value::retained_clone::RetainedCloneGrant> = const { std::cell::OnceCell::new() };
}

/// 🔁️ One turn of the host around the mounted app: maintenance, publication, the pending result page with its ACK, and the effects it published.
async fn turn(app: &mut SourcingTestApp, instance: u32, effects: &mut Vec<Effect>, lanes: &mut Vec<TypedOperationResultLane>) {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let grant = FRESH_GRANT.with(|slot| *slot.get_or_init(|| app.1.cx().retained_grant()));
    laws::fixture_renew_turn(app.1.cx(), semio_plugin::artifact_app_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("renew the host turn");
    std::thread::yield_now();
    app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("maintenance");
    app.0.advance_typed_operation_publication(&mut laws::fixture_identity(), app.1.cx()).await.expect("publication");
    if let Some(mut page) = laws::take_fixture_result_page(&mut app.0, instance, policy.maintenance).expect("result page") {
        lanes.push(page.lane);
        let token = laws::close_fixture_result_page(&mut page, policy.close);
        assert!(app.0.acknowledge_typed_operation_result(token).expect("ack"));
    }
    while let Some(effect) = app.0.take_typed_operation_effect() {
        effects.push(effect);
    }
    let _ = app.0.take_typed_operation_event();
    while app.0.take_typed_operation_ui_progress().is_some() {}
    while app.0.take_typed_operation_composed_result().is_some() {}
    let _ = app.0.take_typed_operation_completion().await.expect("completion");
    let _ = app.0.take_typed_operation_ui_scope();
}

fn visible_units(app: &SourcingTestApp) -> Vec<(u64, u64, u64, bool)> {
    app.0.tools.operation_progress_snapshot().into_iter().filter(|operation| operation.tool_id == "stockFromCatalogue").map(|operation| (operation.operation_id, operation.generation, operation.completed_units, operation.cancelling)).collect()
}

/// ⚖️ LAW (a, c): through the mounted app the restock is listed as visible progress from its first checkpoint, its units never go down, and it publishes the same catalogue the whole merge builds.
#[semio_framework_async_macros::async_test]
async fn restock_job_lists_monotone_progress_and_publishes_the_whole_merge() {
    let mut app = new_app().await;
    let before = app.snapshot().expect("snapshot");
    let instance = laws::meta("local").instance_id;
    dispatch_meta(&mut app, &SourcingCurationCommand::StockFromCatalogue(StockFromCatalogue {}), &laws::meta("local")).await;
    let (mut effects, mut lanes, mut units) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..100_000 {
        turn(&mut app, instance, &mut effects, &mut lanes).await;
        units.extend(visible_units(&app).into_iter().map(|operation| operation.2));
        if !app.has_pending_typed_operations() {
            break;
        }
    }
    effects.extend(settle(&mut app).await);
    assert!(!units.is_empty(), "the restock is listed as visible progress once it checkpoints, so its Cancel control can appear");
    assert!(units.windows(2).all(|pair| pair[0] <= pair[1]), "progress units never go down: {units:?}");
    assert!(!lanes.contains(&TypedOperationResultLane::Fault));
    assert_eq!(loaded(&effects).expect("the restock publishes a document load"), whole_merge(&before, "[]"));
    assert!(visible_units(&app).is_empty(), "a finished restock is no longer listed");
}

/// ⚖️ LAW (b): a cancel after the first checkpoint ends the restock without a fault and without any document change.
#[semio_framework_async_macros::async_test]
async fn restock_cancelled_after_its_first_checkpoint_leaves_the_document_unchanged() {
    let mut app = new_app().await;
    let before = app.snapshot().expect("snapshot");
    let actor = laws::meta("local");
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    dispatch_meta(&mut app, &SourcingCurationCommand::StockFromCatalogue(StockFromCatalogue {}), &actor).await;
    let (mut effects, mut lanes) = (Vec::new(), Vec::new());
    let mut listed = None;
    for _ in 0..100_000 {
        turn(&mut app, actor.instance_id, &mut effects, &mut lanes).await;
        if let Some(operation) = visible_units(&app).first() {
            listed = Some(*operation);
            break;
        }
        assert!(app.has_pending_typed_operations(), "the restock must be listed before it finishes");
    }
    let (operation, generation, ..) = listed.expect("the restock lists its first checkpoint");
    assert!(effects.is_empty(), "nothing is published before the restock completes");
    let cancel = semio_framework_value::DslValue::object([
        ("operationId".to_owned(), semio_framework_value::DslValue::String(format!("{operation:016x}"))),
        ("generation".to_owned(), semio_framework_value::DslValue::String(format!("{generation:016x}"))),
    ]);
    laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(cancel), &actor, &mut laws::fixture_identity(), app.1.cx(), policy.close).await.expect("cancel the exact restock generation");
    for _ in 0..100_000 {
        if !app.has_pending_typed_operations() {
            break;
        }
        turn(&mut app, actor.instance_id, &mut effects, &mut lanes).await;
    }
    effects.extend(settle(&mut app).await);
    assert!(loaded(&effects).is_none(), "a cancelled restock publishes no document: {effects:?}");
    assert!(!lanes.contains(&TypedOperationResultLane::Fault), "an explicit Cancel is a normal terminal outcome");
    assert!(visible_units(&app).is_empty());
    assert_eq!(app.snapshot().expect("snapshot"), before, "the document is unchanged");
}

/// ⚖️ LAW (d): the restock is listed as visible progress, with zero units and so its Cancel control, immediately after its dispatch, before any maintenance turn has run, and is delisted once it ends.
#[semio_framework_async_macros::async_test]
async fn restock_is_listed_from_dispatch_before_its_first_step() {
    let mut app = new_app().await;
    let instance = laws::meta("local").instance_id;
    dispatch_meta(&mut app, &SourcingCurationCommand::StockFromCatalogue(StockFromCatalogue {}), &laws::meta("local")).await;
    let listed = visible_units(&app);
    assert_eq!(listed.len(), 1, "the dispatched restock is listed at once: {listed:?}");
    assert_eq!(listed[0].2, 0, "no step has completed yet");
    assert!(!listed[0].3, "an uncancelled restock is not cancelling");
    let (mut effects, mut lanes) = (Vec::new(), Vec::new());
    for _ in 0..100_000 {
        turn(&mut app, instance, &mut effects, &mut lanes).await;
        if !app.has_pending_typed_operations() {
            break;
        }
    }
    effects.extend(settle(&mut app).await);
    assert!(loaded(&effects).is_some(), "the restock still publishes its document load");
    assert!(visible_units(&app).is_empty(), "a finished restock is delisted");
}

/// ⚖️ LAW (e): a cancel sent while the restock is still pending, before any maintenance turn, ends it as a normal cancelled outcome: no fault, no document load, the document unchanged, the operation delisted and nothing left pending.
#[semio_framework_async_macros::async_test]
async fn restock_cancelled_while_still_pending_leaves_the_document_unchanged() {
    let mut app = new_app().await;
    let before = app.snapshot().expect("snapshot");
    let actor = laws::meta("local");
    FRESH_GRANT.with(|slot| *slot.get_or_init(|| app.1.cx().retained_grant()));
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    dispatch_meta(&mut app, &SourcingCurationCommand::StockFromCatalogue(StockFromCatalogue {}), &actor).await;
    let listed = visible_units(&app);
    assert_eq!(listed.len(), 1, "the dispatched restock is listed before any turn: {listed:?}");
    let (operation, generation, ..) = listed[0];
    let cancel = semio_framework_value::DslValue::object([
        ("operationId".to_owned(), semio_framework_value::DslValue::String(format!("{operation:016x}"))),
        ("generation".to_owned(), semio_framework_value::DslValue::String(format!("{generation:016x}"))),
    ]);
    laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(cancel), &actor, &mut laws::fixture_identity(), app.1.cx(), policy.close).await.expect("cancel the pending restock by its exact identity");
    assert!(visible_units(&app).iter().all(|listed| listed.3), "a cancelled pending restock lists as cancelling until it ends");
    let (mut effects, mut lanes) = (Vec::new(), Vec::new());
    for _ in 0..100_000 {
        if !app.has_pending_typed_operations() {
            break;
        }
        turn(&mut app, actor.instance_id, &mut effects, &mut lanes).await;
    }
    effects.extend(settle(&mut app).await);
    assert!(!app.has_pending_typed_operations(), "nothing stays pending after the cancel");
    assert!(loaded(&effects).is_none(), "a cancelled restock publishes no document: {effects:?}");
    assert!(!lanes.contains(&TypedOperationResultLane::Fault), "an explicit Cancel is a normal terminal outcome");
    assert!(lanes.contains(&TypedOperationResultLane::Terminal), "the typed outcome of a user-requested cancel is the Terminal lane: {lanes:?}");
    assert!(visible_units(&app).is_empty(), "the cancelled restock is delisted");
    let tools = &app.0.tools;
    assert!(tools.latest_wins_commands.is_empty(), "no pending command is left");
    assert!(tools.tool_operations.is_empty(), "no mounted operation is left");
    assert_eq!(tools.tool_cancellations.active_operation_count(), 0, "every cancellation lease is terminal-empty");
    assert!(tools.typed_operation_reservations.iter().all(Option::is_none), "every operation slot reservation is released");
    assert!(!tools.operation_progress_retired, "the retired progress state is drained");
    assert_eq!(app.snapshot().expect("snapshot"), before, "the document is unchanged");
}
