//! 🧯️ Mounted cancellation and recovery of the registered array command.
use super::{MountedXlsx, XlsxEditor, mounted_dispatch, mounted_edits, mounted_laws, mounted_load_workbook, mounted_settle, mounted_xlsx};
use calamine::Reader;
use semio_plugin::{ArtifactEditor, MountedOwnerPolicyV1, PluginApp, ViewModel, app::TypedOperationResultLane};
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::activity;
use semio_ui_locale::{Locale, Terminology};
use serde_json::{Value, json};

const CREATE: &str = "create-array-formula";
const CANCEL: &str = "cancelTypedOperation";

fn cancellation_binding(node: &Value) -> Option<&Value> {
    match node {
        Value::Object(fields) if node["action"]["name"] == CANCEL && fields.contains_key("args") => Some(node),
        Value::Object(fields) => fields.values().find_map(cancellation_binding),
        Value::Array(children) => children.iter().find_map(cancellation_binding),
        _ => None,
    }
}

async fn render_activity(app: &mut MountedXlsx) -> Value {
    let view = ViewModel::new(Locale::En, Terminology::Native);
    let source = mounted_laws::render_registered_fixture_app(&mut app.0, activity::BODY_KEY, &view, app.1.cx())
        .await.expect("mounted activity render with no worksheet windows");
    serde_json::from_str(&source).expect("mounted activity tree")
}

async fn advance_operation(app: &mut MountedXlsx, turns: usize) -> (mounted_laws::TypedOperationFixtureReceipt, bool) {
    let (receipt, _, finished) = mounted_laws::advance_registered_typed_operation_within(&mut app.0, mounted_laws::meta("local").instance_id, mounted_laws::fixture_mounted_policy(), &mut mounted_laws::fixture_identity(), app.1.cx(), turns)
        .await
        .expect("funded mounted operation turn");
    (receipt, finished)
}

#[semio_framework_async_macros::async_test]
async fn registered_array_cancel_preserves_workbook_and_allows_identical_retry() {
    let case: Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let sheet = case["targetSheet"].as_str().unwrap();
    let formula = case["cancelRetryFormula"].as_str().unwrap();
    let input = json!({ "sheetName": sheet, "range": case["range"], "value": formula });
    let bounds = case["arrayBounds"].as_array().unwrap();
    let (first_row, result_col) = (u32::try_from(bounds[0].as_u64().unwrap()).unwrap(), u32::try_from(bounds[1].as_u64().unwrap()).unwrap());
    let sources = case["sourceValues"].as_array().unwrap();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook(&mut app, &case).await;
    for (row, value) in (first_row..).zip(sources) {
        let snapshot = app.0.snapshot().unwrap();
        let vacancy = super::xlsx_cell_vacancy_address(&snapshot, sheet, row, 0).unwrap();
        mounted_dispatch(
            &mut app,
            "set-cell",
            json!({
                "sheetName": sheet, "row": row, "column": 0, "revision": vacancy.worksheet.revision,
                "value": value.to_string(), "locale": "en"
            }),
        )
        .await;
        assert_eq!(mounted_settle(&mut app).await.completions, 1);
    }
    let before = app.0.snapshot().unwrap();
    let edits = mounted_edits(&mut app).await;
    let revision = app.0.stores.store.content_revision();
    let outstanding = app.0.stores.store.outstanding_snapshot_read_count();
    mounted_dispatch(&mut app, CREATE, input.clone()).await;
    let minimum = case["cancelAfterCompletedUnits"].as_u64().unwrap();
    let mut progress = None;
    for _ in 0..case["maxTurns"].as_u64().unwrap() {
        progress = app.0.tools.operation_progress_snapshot().into_iter().find(|operation| operation.tool_id == CREATE && operation.completed_units >= minimum);
        if progress.is_some() {
            break;
        }
        let (receipt, finished) = advance_operation(&mut app, 1).await;
        assert_eq!(receipt.completions, 0, "registered array completed before cancellable progress in lanes {:?}", receipt.lanes);
        assert!(!finished, "registered array ended before cancellable progress");
    }
    let progress = progress.expect("registered array must perform multiple retained progress units");
    assert_eq!(app.0.snapshot().unwrap(), before);
    let rendered = render_activity(&mut app).await;
    let binding = cancellation_binding(&rendered).expect("the app exposes cancellation for the live operation");
    assert_eq!(binding["action"]["scope"].as_str(), Some(super::create_xlsx_editor().controller_id.as_str()));
    let exact = json!({ "operationId": format!("{:016x}", progress.operation_id), "generation": format!("{:016x}", progress.generation) });
    assert_eq!(binding["args"], exact);
    let mut stale = exact.clone();
    let flip = u64::from_str_radix(case["staleGenerationXor"].as_str().unwrap(), 16).unwrap();
    stale["generation"] = format!("{:016x}", progress.generation ^ flip).into();
    let rejected = mounted_laws::dispatch_fixture_action(
        &mut app.0,
        CANCEL,
        Some(semio_framework_value::DslValue::from(&stale)),
        &mounted_laws::meta("local"),
        &mut mounted_laws::fixture_identity(),
        app.1.cx(),
        MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close,
    )
    .await
    .is_err();
    assert!(rejected);
    assert!(app.0.tools.operation_progress_snapshot().iter().any(|operation| operation.operation_id == progress.operation_id && operation.generation == progress.generation && !operation.cancelling));

    mounted_laws::dispatch_fixture_action(
        &mut app.0, CANCEL, Some(semio_framework_value::DslValue::from(&exact)),
        &mounted_laws::meta("local"), &mut mounted_laws::fixture_identity(), app.1.cx(),
        MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close,
    ).await.expect("admit cancellation for the registered operation");
    let cancellation = mounted_settle(&mut app).await;
    assert!(cancellation.lanes.contains(&TypedOperationResultLane::Terminal));
    assert!(!cancellation.lanes.contains(&TypedOperationResultLane::Fault));
    assert_eq!(app.0.stores.store.content_revision(), revision);
    assert_eq!(app.0.stores.store.outstanding_snapshot_read_count(), outstanding);
    assert_eq!(mounted_edits(&mut app).await, edits);
    assert_eq!(app.0.snapshot().unwrap(), before);
    assert!(cancellation_binding(&render_activity(&mut app).await).is_none());
    for _ in 0..case["lateTurns"].as_u64().unwrap() {
        let cx = app.1.cx();
        let grant = cx.retained_grant().restricted_by(mounted_laws::fixture_mounted_policy().preparation);
        mounted_laws::fixture_renew_turn(cx, mounted_laws::OriginalFixtureCaller::turn_fuel(), grant).unwrap();
        app.0.advance_typed_operation_publication(&mut mounted_laws::fixture_identity(), cx).await.unwrap();
        assert!(app.0.take_typed_operation_completion().await.unwrap().is_none());
        assert!(!app.0.has_pending_typed_operations());
    }

    let cancelled_bytes = XlsxEditor::encode_natural_file(&app.0.snapshot().unwrap()).unwrap();
    let mut cancelled: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(cancelled_bytes)).unwrap();
    let unmodified = cancelled.worksheet_range(sheet).unwrap();
    for (row, value) in (first_row - 1..).zip(sources) {
        assert_eq!(unmodified.get_value((row, 0)), Some(&calamine::Data::Float(value.as_f64().unwrap())));
        assert!(unmodified.get_value((row, result_col)).is_none());
    }
    assert!(cancelled.worksheet_formula(sheet).unwrap().is_empty());

    mounted_dispatch(&mut app, CREATE, input).await;
    let retry = mounted_settle(&mut app).await;
    assert_eq!(retry.completions, 1);
    assert!(mounted_edits(&mut app).await > edits);
    let retry_bytes = XlsxEditor::encode_natural_file(&app.0.snapshot().unwrap()).unwrap();
    let mut reopened: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(retry_bytes)).unwrap();
    let anchor = (first_row - 1, result_col);
    assert_eq!(reopened.worksheet_formula(sheet).unwrap().get_value(anchor).map(String::as_str), formula.strip_prefix('='));
    let values = reopened.worksheet_range(sheet).unwrap();
    for (row, value) in (anchor.0..).zip(case["expectedCachedValues"].as_array().unwrap()) {
        assert_eq!(values.get_value((row, result_col)), Some(&calamine::Data::Float(value.as_f64().unwrap())));
    }
}
