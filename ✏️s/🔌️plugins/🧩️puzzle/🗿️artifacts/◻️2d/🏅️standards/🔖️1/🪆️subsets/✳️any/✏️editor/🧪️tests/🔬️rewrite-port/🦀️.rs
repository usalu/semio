//! ♻️ LAW: the `rewrite:in` port publishes one undoable group, and every refusal or cancellation leaves the board untouched.

use crate::editor::puzzle2d::session::PUZZLE2D_REWRITE_INPUT_PORT;
use crate::editor::puzzle2d::Puzzle2dPlayApp;
use crate::editor::puzzle2d::testkit::{Puzzle2dApp, concrete_forest_app, dispatch, fixture_of, meta};
use semio_plugin::{ArtifactEditor, Media, MediaPayload};
use semio_plugin::app::{OriginalMediaImport, PluginApp};
use semio_plugin::artifact_app_laws::{OriginalFixtureCaller, ensure_fixture_cancellation_issuer, fixture_mounted_policy, fixture_renew_turn, retain_original_ownership_receipts};
use semio_s_artifact_trinity_rewriting_inferences::rule_media::{REWRITE_MEDIA_SCHEMA, REWRITE_MEDIA_TYPE};

const FIXTURE: &str = include_str!("🧫️fixtures/♻️rewrite.json");

fn invocation(name: &str, schema: &str) -> Media {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("rewrite fixture");
    Media { media_type: REWRITE_MEDIA_TYPE, payload: MediaPayload::Structured { schema: schema.into(), json: fixture[name].to_string() } }
}

fn board(app: &Puzzle2dApp) -> String {
    fixture_of(app).to_string()
}

async fn mount(app: &mut Puzzle2dApp, media: Media) -> OriginalMediaImport {
    let cx = app.1.cx();
    semio_framework_job::testkit::issue_initiating_event(cx, OriginalFixtureCaller::event_stock()).expect("issue the mounted import event");
    let grant = cx.original_turn_ceiling().0;
    ensure_fixture_cancellation_issuer(&mut app.0, cx).expect("mounted cancellation issuer");
    let action = meta("local");
    let mut media = Some(media);
    let mut progress = OriginalMediaImport::default();
    let mut receipts = Vec::new();
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), grant).expect("renew the original import turn");
        assert!(!app.0.advance_original_media_import(PUZZLE2D_REWRITE_INPUT_PORT, &mut media, &action, &mut progress, cx).await.expect("original media import advances"));
        retain_original_ownership_receipts(&mut app.0, fixture_mounted_policy(), &mut receipts).expect("collect original mount receipts");
        if progress.operation.is_some() {
            return progress;
        }
    }
    panic!("the rewrite:in import did not mount: {}", app.0.close_diagnostic());
}

async fn finish(app: &mut Puzzle2dApp, progress: &mut OriginalMediaImport) -> Result<(), semio_plugin::__job::OriginalTurnFailure> {
    let policy = fixture_mounted_policy();
    let fuel = OriginalFixtureCaller::turn_fuel();
    let grant = app.1.cx().original_turn_ceiling().0;
    let mut receipts = Vec::new();
    let action = meta("local");
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(app.1.cx(), fuel, grant).expect("renew the original import turn");
        if app.0.advance_original_media_import(PUZZLE2D_REWRITE_INPUT_PORT, &mut None, &action, progress, app.1.cx()).await? {
            return Ok(());
        }
        fixture_renew_turn(app.1.cx(), fuel, grant).expect("renew the publication turn");
        semio_plugin::with_authoring_identity!(|identity| ::semio_framework_async::poll::resolve_ready(
            app.0.advance_typed_operation_publication(&mut identity, app.1.cx())
        )).expect("advance the mounted producer");
        if let Some(mut page) = semio_plugin::artifact_app_laws::take_fixture_result_page(&mut app.0, action.instance_id, policy.preparation, app.1.cx()).expect("present the mounted import result") {
            semio_plugin::artifact_app_laws::close_fixture_result_page(&mut page, policy.close, app.1.cx()).expect("close original page");
        }
        retain_original_ownership_receipts(&mut app.0, policy, &mut receipts).expect("collect original publication receipts");
        fixture_renew_turn(app.1.cx(), fuel, grant).expect("renew the maintenance turn");
        app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("maintain original publication");
        retain_original_ownership_receipts(&mut app.0, policy, &mut receipts).expect("collect original retirement receipts");
        while app.0.take_typed_operation_ui_progress().is_some() {}
        while app.0.take_typed_operation_completion().await.expect("drain completion").is_some() {}
    }
    panic!("the rewrite:in import never answered: {}", app.0.close_diagnostic());
}

#[test]
fn the_rewrite_port_is_declared_in_both_languages() {
    let io = <Puzzle2dPlayApp as ArtifactEditor>::io().expect("puzzle2d declares an AppIo");
    let port = io.ports.iter().find(|port| port.id == PUZZLE2D_REWRITE_INPUT_PORT).expect("rewrite:in port declared");
    assert_eq!(port.media_type, REWRITE_MEDIA_TYPE);
    assert_eq!(port.kind_id.as_deref(), Some(REWRITE_MEDIA_SCHEMA));
    assert!(<Puzzle2dPlayApp as ArtifactEditor>::accepts_original_structured_media(&port.id, REWRITE_MEDIA_SCHEMA, &REWRITE_MEDIA_TYPE));
}

#[semio_framework_async_macros::async_test]
async fn a_rewrite_applies_as_one_edit_that_one_undo_reverts() {
    let mut app = concrete_forest_app();
    let before = board(&app);
    let mut progress = mount(&mut app, invocation("connect", REWRITE_MEDIA_SCHEMA)).await;
    assert_eq!(board(&app), before, "a mounted producer has not published");
    finish(&mut app, &mut progress).await.expect("the rewrite completes");
    let after = fixture_of(&app);
    assert_eq!(after.get("nodes").and_then(|nodes| nodes.as_array()).map(|nodes| nodes.len()), Some(2));
    assert_eq!(after.get("edges").and_then(|edges| edges.as_array()).map(|edges| edges.len()), Some(1));
    dispatch(&mut app, "undo", None, None).expect("one undo restores the board");
    assert_eq!(board(&app), before);
}

#[semio_framework_async_macros::async_test]
async fn a_foreign_schema_and_a_non_terminating_rule_are_refused_without_an_edit() {
    for (name, schema, reason) in [("connect", "kit.catalog", "trinity.rewrite.invocation"), ("grow", REWRITE_MEDIA_SCHEMA, "step-limit")] {
        let mut app = concrete_forest_app();
        let before = board(&app);
        let mut progress = mount(&mut app, invocation(name, schema)).await;
        let refused = finish(&mut app, &mut progress).await.expect_err("the rewrite is refused");
        assert!(format!("{refused:?}").contains(reason), "{refused:?}");
        assert_eq!(board(&app), before);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_cancelled_rewrite_publishes_nothing() {
    use semio_plugin::app::CANCEL_TYPED_OPERATION_ACTION_ID;

    let mut app = concrete_forest_app();
    let before = board(&app);
    let progress = mount(&mut app, invocation("endless", REWRITE_MEDIA_SCHEMA)).await;
    let operation = progress.operation.expect("exact mounted rewrite operation");
    let policy = fixture_mounted_policy();
    let grant = app.1.cx().retained_grant();
    let mut receipts = Vec::new();
    for _ in 0..8 {
        fixture_renew_turn(app.1.cx(), OriginalFixtureCaller::turn_fuel(), grant).expect("renew the rewrite worker turn");
        semio_plugin::with_authoring_identity!(|identity| ::semio_framework_async::poll::resolve_ready(
            app.0.advance_typed_operation_publication(&mut identity, app.1.cx())
        )).expect("advance one rewrite turn");
        retain_original_ownership_receipts(&mut app.0, policy, &mut receipts).expect("collect original publication receipts");
    }
    assert!(app.0.has_pending_typed_operations());
    assert_eq!(board(&app), before);
    let target = semio_framework_pack_json::json!({ "operationId": format!("{:016x}", operation.operation.0), "generation": format!("{:016x}", operation.generation.0) });
    dispatch(&mut app, CANCEL_TYPED_OPERATION_ACTION_ID, Some(&target), None).expect("cancel pending rewrite");
    assert!(!app.0.has_pending_typed_operations());
    assert_eq!(board(&app), before);
}

#[test]
fn design_out_answers_the_board_document() {
    let snapshot = crate::editor::puzzle2d::snapshot::Puzzle2dPlaySnapshot::new(crate::standards::v1::subsets::any::schema::empty_puzzle2d_snapshot());
    let history = semio_plugin::HistoryView::empty();
    let view = semio_plugin::ArtifactView::new(&snapshot, &history);
    let media = <Puzzle2dPlayApp as ArtifactEditor>::export_media("design:out", &view).expect("design:out exports");
    let MediaPayload::Structured { schema, json } = media.payload else { panic!("a structured board") };
    let board: serde_json::Value = serde_json::from_str(&json).expect("board JSON");
    assert_eq!(board["schema"], schema.as_str());
}
