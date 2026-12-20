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
        Effect::LoadDocument { pack, .. } | Effect::LoadOperationDocument { pack, .. } => Some(<CurationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).expect("decode restocked pack")),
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

#[test]
fn restock_keeps_the_first_kind_when_distinct_modules_share_an_id() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/📇️restock/🔣️.json")).expect("restock fixture");
    let document = empty_document();
    let mut run = StockRun::begin(&document, &fixture["contributions"].to_string());
    assert_eq!(run.total(), StockRun::begin(&document, "[]").total() + 2);
    while run.advance() {}
    let actual: Vec<_> = crate::stock_of(&run.finish(&document)).into_iter().filter(|kind| kind.id.starts_with("restock-")).map(|kind| (kind.id, kind.module_id, kind.name)).collect();
    assert_eq!(serde_json::to_value(actual).expect("encode stock"), fixture["expected"]);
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
    if let Some(mut page) = laws::take_fixture_result_page(&mut app.0, instance, policy.maintenance, app.1.cx()).expect("result page") {
        lanes.push(page.lane);
        let token = laws::close_fixture_result_page(&mut page, policy.close, app.1.cx()).expect("close result page");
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
    let (operation, generation, ..) = visible_units(&app)[0];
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
    let origin = effects.iter().find_map(|effect| match effect {
        Effect::LoadOperationDocument { origin, .. } => Some(origin),
        _ => None,
    }).expect("typed Restock transfers its exact archive authority");
    assert_eq!(origin.receiver, instance);
    assert_eq!(origin.operation, operation.to_string());
    assert_eq!(origin.generation, generation.to_string());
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
    let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, 1, policy_interactive(), &mut laws::fixture_identity(), app.1.cx()).await.expect("complete original typed operation settlement");
    effects.extend(receipt.effects);
    lanes.extend(receipt.lanes.iter().copied());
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

fn policy_interactive() -> semio_plugin::MountedOwnerPolicyV1 {
    semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT
}

async fn cancel_restock(app: &mut SourcingTestApp, operation: u64, generation: u64) -> Result<(), semio_plugin::Fault> {
    let actor = laws::meta("local");
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let cancel = semio_framework_value::DslValue::object([
        ("operationId".to_owned(), semio_framework_value::DslValue::String(format!("{operation:016x}"))),
        ("generation".to_owned(), semio_framework_value::DslValue::String(format!("{generation:016x}"))),
    ]);
    laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(cancel), &actor, &mut laws::fixture_identity(), app.1.cx(), policy.close).await.map(|_| ()).map_err(|failure| semio_plugin::Fault::from(format!("{failure:?}")))
}

async fn drain(app: &mut SourcingTestApp, effects: &mut Vec<Effect>, lanes: &mut Vec<TypedOperationResultLane>) {
    let instance = laws::meta("local").instance_id;
    for _ in 0..100_000 {
        if !app.has_pending_typed_operations() {
            break;
        }
        turn(app, instance, effects, lanes).await;
    }
    effects.extend(settle(app).await);
}

/// ⚖️ LAW (f): repeated or unknown cancellation is a benign no-op and changes no document state.
#[semio_framework_async_macros::async_test]
async fn restock_cancel_twice_and_after_completion_are_benign_no_ops() {
    let mut app = new_app().await;
    let before = app.snapshot().expect("snapshot");
    let actor = laws::meta("local");
    dispatch_meta(&mut app, &SourcingCurationCommand::StockFromCatalogue(StockFromCatalogue {}), &actor).await;
    let (operation, generation, ..) = visible_units(&app)[0];
    cancel_restock(&mut app, operation, generation).await.expect("the first cancel is accepted");
    cancel_restock(&mut app, operation, generation).await.expect("a second cancel of the same operation is a no-op");
    let (mut effects, mut lanes) = (Vec::new(), Vec::new());
    drain(&mut app, &mut effects, &mut lanes).await;
    assert!(!lanes.contains(&TypedOperationResultLane::Fault), "no fault after a double cancel: {lanes:?}");
    assert!(loaded(&effects).is_none());
    cancel_restock(&mut app, operation, generation).await.expect("a retired cancellation has no confirmed outcome");
    cancel_restock(&mut app, u64::MAX, generation).await.expect("an unknown operation has no confirmed outcome");
    assert_eq!(app.snapshot().expect("snapshot"), before, "the document is unchanged");
    dispatch_meta(&mut app, &SourcingCurationCommand::StockFromCatalogue(StockFromCatalogue {}), &actor).await;
    let (operation, generation, ..) = visible_units(&app)[0];
    let (mut effects, mut lanes) = (Vec::new(), Vec::new());
    drain(&mut app, &mut effects, &mut lanes).await;
    cancel_restock(&mut app, operation, generation).await.expect("a retired operation has no retained outcome");
    assert_eq!(loaded(&effects).expect("the finished restock published"), whole_merge(&before, "[]"));
}

/// ⚖️ LAW (g): a cancelled restock leaves no state behind: the next Restock runs to completion and publishes the whole merge.
#[semio_framework_async_macros::async_test]
async fn restock_after_a_cancelled_restock_publishes_the_whole_merge() {
    let mut app = new_app().await;
    let before = app.snapshot().expect("snapshot");
    let actor = laws::meta("local");
    dispatch_meta(&mut app, &SourcingCurationCommand::StockFromCatalogue(StockFromCatalogue {}), &actor).await;
    let (operation, generation, ..) = visible_units(&app)[0];
    cancel_restock(&mut app, operation, generation).await.expect("cancel");
    let (mut effects, mut lanes) = (Vec::new(), Vec::new());
    drain(&mut app, &mut effects, &mut lanes).await;
    assert!(loaded(&effects).is_none());
    dispatch_meta(&mut app, &SourcingCurationCommand::StockFromCatalogue(StockFromCatalogue {}), &actor).await;
    let (mut effects, mut lanes) = (Vec::new(), Vec::new());
    drain(&mut app, &mut effects, &mut lanes).await;
    assert!(!lanes.contains(&TypedOperationResultLane::Fault), "the restock after a cancel does not fault: {lanes:?}");
    assert_eq!(loaded(&effects).expect("the restock after a cancel publishes"), whole_merge(&before, "[]"));
}

/// ⚖️ LAW (h): whenever the restock is listed (its Cancel control is offered) after `turns` maintenance turns, a Cancel sent at that moment wins: the restock ends cancelled, publishes no document and leaves the document unchanged. A restock that already left the list by then is not cancellable and is skipped.
async fn cancel_wins_after(turns: usize) {
    let actor = laws::meta("local");
    let mut app = new_app().await;
    let before = app.snapshot().expect("snapshot");
    dispatch_meta(&mut app, &SourcingCurationCommand::StockFromCatalogue(StockFromCatalogue {}), &actor).await;
    let (mut effects, mut lanes) = (Vec::new(), Vec::new());
    for _ in 0..turns {
        if !app.has_pending_typed_operations() {
            break;
        }
        turn(&mut app, actor.instance_id, &mut effects, &mut lanes).await;
    }
    let Some(&(operation, generation, ..)) = visible_units(&app).first() else { return };
    cancel_restock(&mut app, operation, generation).await.expect("a cancel of a listed restock is accepted");
    drain(&mut app, &mut effects, &mut lanes).await;
    assert!(loaded(&effects).is_none(), "a cancel sent after {turns} turns while the restock was listed must win, yet it published");
    assert!(!lanes.contains(&TypedOperationResultLane::Fault), "after {turns} turns: {lanes:?}");
    assert_eq!(app.snapshot().expect("snapshot"), before, "the document changed although Cancel was sent after {turns} turns");
}

/// ⚖️ LAW (i): worker completion alone does not make an unpublished restock too late to cancel.
#[semio_framework_async_macros::async_test]
async fn cancel_after_worker_completion_before_publication_wins() {
    let actor = laws::meta("local");
    let mut app = new_app().await;
    let before = app.snapshot().expect("snapshot");
    dispatch_meta(&mut app, &SourcingCurationCommand::StockFromCatalogue(StockFromCatalogue {}), &actor).await;
    let (operation, generation, ..) = visible_units(&app)[0];
    let (mut effects, mut lanes) = (Vec::new(), Vec::new());
    for _ in 0..100_000 {
        if app.0.tools.tool_operations.get(operation).is_some_and(|mounted| mounted.terminal_seen) { break; }
        turn(&mut app, actor.instance_id, &mut effects, &mut lanes).await;
    }
    assert!(app.0.tools.tool_operations.get(operation).is_some_and(|mounted| mounted.terminal_seen), "the worker reached its terminal state");
    assert!(!visible_units(&app).is_empty(), "the unpublished operation remains cancellable");
    assert!(loaded(&effects).is_none(), "the publication has not committed");
    cancel_restock(&mut app, operation, generation).await.expect("worker completion is not publication");
    drain(&mut app, &mut effects, &mut lanes).await;
    assert!(loaded(&effects).is_none(), "cancellation prevents the unpublished merge");
    assert!(!lanes.contains(&TypedOperationResultLane::Fault), "{lanes:?}");
    assert_eq!(app.snapshot().expect("snapshot"), before);
}

/// ⚖️ LAW (j): the cancellation control disappears when the source effect leaves the operation.
#[semio_framework_async_macros::async_test]
async fn restock_progress_closes_at_effect_handoff() {
    let actor = laws::meta("local");
    let mut app = new_app().await;
    dispatch_meta(&mut app, &SourcingCurationCommand::StockFromCatalogue(StockFromCatalogue {}), &actor).await;
    let (operation, generation, ..) = visible_units(&app)[0];
    let (operation_key, generation_key) = (operation.to_string(), generation.to_string());
    let mut identity = laws::fixture_identity();
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        let (receipt, _, finished) = laws::advance_registered_typed_operation_within(
            &mut app.0, actor.instance_id, policy_interactive(), &mut identity, app.1.cx(), 1,
        ).await.expect("one admitted host publication turn");
        if let Some(origin) = receipt.effects.iter().find_map(|effect| match effect {
            Effect::LoadOperationDocument { origin, .. } => Some(origin),
            _ => None,
        }) {
            assert_eq!(origin.receiver, actor.instance_id);
            assert_eq!(origin.operation, operation_key);
            assert_eq!(origin.generation, generation_key);
            assert!(visible_units(&app).is_empty(), "the handed-off effect is no longer cancellable");
            let _ = settle(&mut app).await;
            return;
        }
        assert!(!finished, "the host settled without a load: {:?}", receipt.lanes);
        assert!(visible_units(&app).iter().any(|row| row.0 == operation && row.1 == generation),
            "Cancel disappeared before the load reached the receiver");
    }
    panic!("the effect did not reach its receiver: {}", app.0.typed_operation_diagnostic());
}

macro_rules! cancel_wins_tests {
    ($($name:ident: $turns:expr),* $(,)?) => {
        $(
            #[semio_framework_async_macros::async_test]
            async fn $name() {
                cancel_wins_after($turns).await;
            }
        )*
    };
}

cancel_wins_tests! {
    a_cancel_listed_after_1_turn_wins: 1,
    a_cancel_listed_after_2_turns_wins: 2,
    a_cancel_listed_after_3_turns_wins: 3,
    a_cancel_listed_after_4_turns_wins: 4,
    a_cancel_listed_after_6_turns_wins: 6,
    a_cancel_listed_after_8_turns_wins: 8,
    a_cancel_listed_after_12_turns_wins: 12,
    a_cancel_listed_after_16_turns_wins: 16,
    a_cancel_listed_after_24_turns_wins: 24,
    a_cancel_listed_after_40_turns_wins: 40,
}
