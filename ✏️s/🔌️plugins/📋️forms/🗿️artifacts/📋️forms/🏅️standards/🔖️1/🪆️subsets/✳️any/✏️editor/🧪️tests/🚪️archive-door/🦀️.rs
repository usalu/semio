//! 🚪️ Forms archive door: every value a stored form can hold, and the edit history that wrote it, reopens through the host's
//! document archive door.

use crate::editor::forms::commands::{add_question, add_step, patch_questions, patch_step, set_spec_json};
use crate::editor::forms::questions::visibility::{operators_for, Operator};
use crate::editor::forms::unit_tests::context::{dispatch, forms_app, OwnedFormsApp};
use crate::editor::forms::FormsCommand;
use semio_plugin::PluginApp;

/// 🌐️ The nesting depth the browser host lends one guest operation, read from the policy its kernel issues every grant from.
fn host_depth() -> usize {
    let policy: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::repo_text!("🧰️framework/🔨️modules/🖼️canvas/🧵️renderer-work/🔣️stock.json")).expect("the kernel's stock policy");
    policy["operation"]["grant"]["maximumDepth"].as_u64().expect("its operation depth") as usize
}

/// 🚪️ Settles one archive load the way the react shell does and names the stuck phase when it never finishes.
async fn load(app: &mut OwnedFormsApp, operation: u64, archive: protocol::DocumentArchivePack, depth: usize) -> Result<(), String> {
    use semio_plugin::artifact_app_laws::{admit_document_archive_load, fixture_renew_turn, OriginalFixtureCaller};
    let fuel = OriginalFixtureCaller::turn_fuel();
    let lent = app.1.cx().retained_grant();
    let grant = semio_framework_value::RetainedCloneGrant { maximum_depth: depth, ..lent };
    admit_document_archive_load(&mut app.0, operation, archive, app.1.cx()).map_err(|error| format!("admission: {error:?}"))?;
    let (mut reached, mut idle) = (0, 0);
    for _ in 0..1_000_000 {
        fixture_renew_turn(app.1.cx(), fuel, grant).map_err(|error| format!("renewal: {error:?}"))?;
        let polled = PluginApp::poll_document_archive_load(&mut app.0, operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|error| format!("status: {error:?}"))?;
        if matches!(polled.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault) {
            PluginApp::acknowledge_document_archive_load(&mut app.0, operation).map_err(|error| format!("acknowledgement: {error:?}"))?;
            return if polled.state == protocol::DocumentArchiveLoadState::Ready { Ok(()) } else { Err(format!("{:?}: {}", polled.state, String::from_utf8_lossy(&polled.fault))) };
        }
        idle = if polled.completed == reached { idle + 1 } else { 0 };
        reached = polled.completed;
        if idle > 10_000 { break; }
        PluginApp::maintenance_step(&mut app.0, app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).map_err(|error| format!("maintenance: {error:?}"))?;
    }
    Err(format!("no progress: {}", PluginApp::document_load_diagnostic(&app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance)))
}

async fn reopen(app: &mut OwnedFormsApp) -> Result<(), String> {
    let archive = PluginApp::document_archive(&app.0).await.map_err(|error| format!("save: {error:?}"))?;
    let saved = app.snapshot().expect("saved snapshot");
    let mut fresh = forms_app().await;
    load(&mut fresh, 71, archive, host_depth()).await?;
    let loaded = fresh.snapshot().expect("loaded snapshot");
    if loaded.definition == saved.definition { Ok(()) } else { Err("the reopened form differs".into()) }
}

async fn question(app: &mut OwnedFormsApp, kind: &str) -> String {
    dispatch(app, FormsCommand::AddQuestion(add_question::AddQuestion { kind: kind.into(), step_id: None, index: None })).await;
    crate::schema::flatten_questions(&app.snapshot().expect("projection")).into_iter().last().expect("the added question").1.id.clone()
}

async fn condition(app: &mut OwnedFormsApp, target: &str, action: &str, value: &str) {
    dispatch(app, FormsCommand::PatchQuestions(patch_questions::PatchQuestions { question_ids: vec![target.into()], field: format!("condition.{action}"), value_json_chunks: vec![semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::from(value))], param_key: Some(String::new()) })).await;
}

async fn page_condition(app: &mut OwnedFormsApp, step: &str, action: &str, value: &str) {
    dispatch(app, FormsCommand::PatchStep(patch_step::PatchStep { step_id: step.into(), field: format!("condition.{action}"), value: value.into() })).await;
}

fn operators(kind: &str) -> impl Iterator<Item = &'static str> + use<'_> { operators_for(kind).iter().copied().map(Operator::id) }

/// 🧮️ Every operator of the visibility rules, as a question condition, a page condition and a calculated expression, written
/// by the real commands and reopened with their edit history.
#[semio_framework_async_macros::async_test]
async fn every_condition_operator_and_its_history_reopens() {
    for kind in ["text", "number", "multi", "date"] {
        let mut app = forms_app().await;
        let source = question(&mut app, kind).await;
        let mut expressions = Vec::new();
        for operator in operators(kind) {
            let shown = question(&mut app, "text").await;
            condition(&mut app, &shown, "add", "").await;
            condition(&mut app, &shown, "question", &source).await;
            condition(&mut app, &shown, "operator", operator).await;
            let authored = crate::schema::locate_question(&app.snapshot().expect("projection"), &shown).expect("the question").question.condition.expect("the authored condition");
            let calculated = question(&mut app, "calculated").await;
            expressions.push((calculated, serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&authored)).expect("expression JSON")));
            dispatch(&mut app, FormsCommand::AddStep(add_step::AddStep {})).await;
            let page = app.snapshot().expect("projection").definition.steps.last().expect("the added page").id.clone();
            page_condition(&mut app, &page, "add", "").await;
            page_condition(&mut app, &page, "question", &source).await;
            page_condition(&mut app, &page, "operator", operator).await;
        }
        let mut document: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&app.snapshot().expect("projection"))).expect("document JSON");
        for block in document["definition"]["steps"].as_array_mut().expect("pages").iter_mut().flat_map(|step| step["blocks"].as_array_mut().expect("questions").iter_mut()) {
            if let Some((_, expression)) = expressions.iter().find(|(id, _)| block["id"] == id.as_str()) { block["expression"] = expression.clone(); }
        }
        dispatch(&mut app, FormsCommand::SetSpecJson(set_spec_json::SetSpecJson { json: document.to_string() })).await;
        assert_eq!(reopen(&mut app).await, Ok(()), "{kind}");
    }
}

/// 🫙️ Null, empty text, empty list and empty object in every position a stored form holds a free value.
#[semio_framework_async_macros::async_test]
async fn every_empty_value_position_reopens() {
    let blanks = [serde_json::Value::Null, serde_json::json!(""), serde_json::json!([]), serde_json::json!({})];
    let questions: Vec<_> = blanks.iter().enumerate().map(|(index, blank)| serde_json::json!({ "id": format!("q{index}"), "label": "Q", "kind": "custom.kind", "default": blank, "params": {}, "score": { "points": 1, "correct": blank }, "condition": { "kind": "eq", "left": { "kind": "var", "name": "q0" }, "right": { "kind": "const", "value": blank } } })).collect();
    let answers: Vec<_> = blanks.iter().enumerate().map(|(index, blank)| serde_json::json!({ "questionId": format!("q{index}"), "label": "Q", "kind": "custom.kind", "value": blank })).collect();
    let mut app = forms_app().await;
    let mut document: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&app.snapshot().expect("projection"))).expect("document JSON");
    document["definition"]["steps"] = serde_json::json!([{ "id": "s", "title": "S", "blocks": questions }]);
    document["responses"] = serde_json::json!([{ "id": "r", "submittedAt": 1, "definitionVersion": "1", "answers": answers }]);
    dispatch(&mut app, FormsCommand::SetSpecJson(set_spec_json::SetSpecJson { json: document.to_string() })).await;
    assert_eq!(app.snapshot().expect("projection").definition.steps[0].blocks.len(), blanks.len(), "the document was authored");
    assert_eq!(reopen(&mut app).await, Ok(()));
}

#[semio_framework_async_macros::async_test]
async fn a_form_with_an_is_answered_condition_on_a_text_question_reopens() {
    let mut app = forms_app().await;
    question(&mut app, "text").await;
    let shown = question(&mut app, "text").await;
    condition(&mut app, &shown, "add", "").await;
    assert!(crate::schema::locate_question(&app.snapshot().expect("projection"), &shown).expect("the question").question.condition.is_some(), "the condition was authored");
    assert_eq!(reopen(&mut app).await, Ok(()));
}

/// 🕳️ A nesting depth no turn can grow into ends the load as a fault naming the axis, the need and the loan, instead of waiting.
#[semio_framework_async_macros::async_test]
async fn a_depth_shortfall_ends_the_load_as_a_named_fault() {
    let mut app = forms_app().await;
    question(&mut app, "text").await;
    let shown = question(&mut app, "text").await;
    condition(&mut app, &shown, "add", "").await;
    let archive = PluginApp::document_archive(&app.0).await.expect("saved archive");
    let mut fresh = forms_app().await;
    let refused = load(&mut fresh, 71, archive, 8).await.expect_err("eight levels do not hold this form");
    assert!(refused.starts_with("Fault: ") && refused.contains("depth") && refused.contains("lent 8"), "{refused}");
    std::mem::forget(fresh);
}
