use semio_framework_test_fixtures::fixture_text;
use semio_framework_value_derive::FromValue;
use crate::{editor::forms::modes::blueprint::windows::try_wizard::config::FormsTryWindowConfig, editor::forms::modes::blueprint::windows::try_wizard::transient::FormsTryWindowTransient};
use semio_s_artifact_forms_forms_commands_try::editor::forms::commands::submit::*;
use protocol::{ColdMutation, Mutation};

#[test]
fn submission_routes_errors_and_prevents_duplicate_responses() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/📨️response/🔣️submission.json")).unwrap();
    let definition: crate::schema::definition::FormsDefinition = semio_framework_pack_json::from_json_str(&fixture["definition"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut spec = crate::forms_snapshot_with_state(crate::FORMS_DOCUMENT_SCHEMA.into(), "submission".into(), "1".into(), None, &definition.steps);
        let chunks = case["values"].as_object().unwrap().iter().map(|(key, value)| (key.clone(), semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::String(value.to_string())]))).collect();
        let transient = FormsTryWindowTransient { try_values: semio_framework_value::FromValue::from_value(semio_framework_value::DslValue::Object(chunks)).unwrap(), ..Default::default() };
        let config = FormsTryWindowConfig { current_step_index: 1, ..Default::default() };
        let (emit, next) = handle_window(&spec, &config, &transient, "revision-a".into(), false, &[]).unwrap();
        if !case["expected"]["errors"].as_array().unwrap().is_empty() {
            assert!(emit.artifact_mutations.is_empty());
            let id = case["expected"]["errors"][0]["questionId"].as_str().unwrap();
            let index = definition.steps.iter().position(|step| step.blocks.iter().any(|question| question.id == id)).unwrap();
            assert_eq!(next.current_step_index, index as u32);
            assert_eq!(next.submitted_response_id, None);
            continue;
        }
        assert_eq!(emit.artifact_mutations.len(), 1);
        assert!(handle_window(&spec, &next, &transient, "revision-a".into(), false, &[]).unwrap().0.artifact_mutations.is_empty(), "a second submit before the commit is visible");
        let (retried, again) = handle_window(&spec, &next, &transient, "revision-a".into(), true, &[]).unwrap();
        assert_eq!(retried.artifact_mutations.len(), 1);
        assert_eq!(again.submitted_response_id, next.submitted_response_id, "a retry keeps the response identity");
        spec = protocol::apply_diff_cold(emit.artifact_mutations[0].diff(&spec).diff(), &spec).expect("valid mutation diff");
        assert_eq!(spec.responses.len(), 1);
        assert_eq!(next.submitted_response_id.as_deref(), Some(spec.responses[0].id.as_str()));
        let answers: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&spec.responses[0].answers)).unwrap();
        assert_eq!(answers, case["expected"]["response"]["answers"]);
        let packed = <FormsTryWindowConfig as pack::snapshot::ArtifactPack>::encode_pack(&next);
        let restored = <FormsTryWindowConfig as pack::snapshot::ArtifactPack>::decode_pack(&packed).unwrap();
        assert_eq!(restored, next);
        let (emit, settled) = handle_window(&spec, &restored, &transient, "revision-b".into(), false, &[]).unwrap();
        assert!(emit.artifact_mutations.is_empty());
        assert!(settled.delivered && settled.answers_json.is_empty() && settled.seen_json.is_empty(), "no local copy of a sent response");
        spec.responses.clear();
        assert!(handle_window(&spec, &settled, &transient, "revision-c".into(), true, &[]).unwrap().0.artifact_mutations.is_empty(), "a discarded response is not sent again");
    }
}

#[semio_framework_async_macros::async_test]
async fn mounted_submission_persists_reopens_exports_and_discards() {
    use crate::editor::forms::{FormsCommand, modes::responses::results};
    use crate::editor::forms::commands::{set_spec_json, export_responses, discard_response};
    use semio_s_artifact_forms_forms_commands_try::editor::forms::commands::{set_try_values, set_try_value};
    use crate::editor::forms::unit_tests::context::{forms_app, settle};
    use semio_plugin::{artifact_app_laws, ActionMeta, PluginApp, ViewModel, ViewWindowInstance};
    use semio_framework::kernel::Effect;
    let mut app = forms_app().await;
    let outcome: Result<(), String> = async {
        let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/📨️response/🔣️submission.json")).map_err(|error| error.to_string())?;
        let definition: crate::schema::definition::FormsDefinition = semio_framework_pack_json::from_json_str(&fixture["definition"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.into_message())?;
        let specification = crate::forms_snapshot_with_state(crate::FORMS_DOCUMENT_SCHEMA.into(), "submission-test".into(), "1".into(), Some("Response Test".into()), &definition.steps);
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &FormsCommand::SetSpecJson(set_spec_json::SetSpecJson { json: semio_framework_pack_json::to_json_string(&specification) }), &artifact_app_laws::meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|error| format!("{error:?}"))?;
        settle(&mut app).await;
        let view = ViewModel { active_mode_id: Some(crate::editor::forms::modes::fill::MODE.into()), window_id: Some("responses-try".into()), window_instances: vec![ViewWindowInstance { id: "responses-try".into(), window_kind_id: crate::editor::forms::support::FORMS_PLAY_WINDOW_TRY.into() }], tree_viewport_rows: Some(32), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
        let kind = view.window_instances[0].window_kind_id.clone();
        let meta = ActionMeta { view_state: Some(std::sync::Arc::new(view.clone())), ..artifact_app_laws::meta("local") };
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &FormsCommand::SetTryValues(set_try_values::SetTryValues {
            values_json: fixture["cases"][0]["values"].to_string().into(), window_id: "responses-try".into(), window_kind_id: kind.clone(), ..Default::default()
        }), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|error| format!("{error:?}"))?;
        let mut receipt = settle(&mut app).await;
        loop {
            let next = receipt.effects.iter().find_map(|effect| match effect { Effect::DispatchAction { action, args: Some(args), .. } if action == set_try_value::SET_TRY_VALUE_STEP_ACTION_ID => Some(args.clone()), _ => None });
            let Some(args) = next else { break; };
            let command = semio_framework_value::FromValue::from_value(args).map_err(|error| format!("{error:?}"))?;
            semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &FormsCommand::SetTryValueStep(command), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|error| format!("{error:?}"))?;
            receipt = settle(&mut app).await;
        }
        let submit = || FormsCommand::Submit(Submit { window_id: "responses-try".into(), window_kind_id: kind.clone(), retry: None });
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &submit(), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|error| format!("{error:?}"))?;
        settle(&mut app).await;
        let snapshot = app.snapshot().map_err(|error| format!("{error:?}"))?;
        if snapshot.responses.len() != 1 { return Err(format!("expected one persisted response, got {}", snapshot.responses.len())); }
        let answers: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&snapshot.responses[0].answers)).map_err(|error| error.to_string())?;
        if answers != fixture["cases"][0]["expected"]["response"]["answers"] { return Err("persisted answers differ from shared submission fixture".into()); }
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &submit(), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|error| format!("{error:?}"))?;
        settle(&mut app).await;
        if app.snapshot().map_err(|error| format!("{error:?}"))?.responses.len() != 1 { return Err("repeat submit duplicated a response".into()); }
        let files = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
        let mut reopened = forms_app().await;
        let reopened_result = semio_plugin::artifact_app_laws::load_document(&mut reopened.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), reopened.1.cx()).await.map_err(|error| format!("{error:?}"));
        if let Err(error) = reopened_result { reopened.close(); return Err(error); }
        let restored = reopened.snapshot().map_err(|error| format!("{error:?}"))?;
        reopened.close();
        if restored.responses != snapshot.responses { return Err("reopening lost a submitted response".into()); }
        let rendered = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, results::BODY, &ViewModel { tree_viewport_rows: Some(32), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }, app.1.cx()).await.map_err(|error| format!("{error:?}"))?;
        if !rendered.contains("Ada") || !rendered.contains("exportResponses") { return Err("responses window did not display saved answers and export".into()); }
        for format in ["json", "csv"] {
            semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &FormsCommand::ExportResponses(export_responses::ExportResponses { format: format.into() }), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|error| format!("{error:?}"))?;
            let receipt = settle(&mut app).await;
            let data = receipt.effects.iter().find_map(|effect| match effect { Effect::DownloadMediaExport { data, .. } => Some(data), _ => None }).ok_or("missing response download")?;
            if format == "json" {
                let decoded: Vec<crate::schema::response::FormsResponse> = semio_framework_pack_json::from_json_str(data,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("{error:?}"))?;
                if decoded != snapshot.responses { return Err("JSON download lost responses".into()); }
            } else {
                let rows: Vec<_> = csv::Reader::from_reader(data.as_bytes()).records().collect::<Result<_, _>>().map_err(|error| error.to_string())?;
                if rows.len() != snapshot.responses.len() || rows[0].len() != snapshot.responses[0].answers.len() + 2 { return Err("CSV download lost a response or a question column".into()); }
            }
        }
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &FormsCommand::DiscardResponse(discard_response::DiscardResponse { id: snapshot.responses[0].id.clone() }), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|error| format!("{error:?}"))?;
        settle(&mut app).await;
        if !app.snapshot().map_err(|error| format!("{error:?}"))?.responses.is_empty() { return Err("discard response did not persist".into()); }
        Ok(())
    }.await;
    app.close();
    outcome.expect("mounted Forms response lifecycle");
}

#[test]
fn a_long_form_submits_in_several_turns_with_every_answer() {
    let steps: Vec<_> = (0..4)
        .map(|page| {
            let blocks = (0..SUBMIT_QUESTIONS_PER_TURN).map(|index| format!(r#"{{"id":"q-{page}-{index}","label":"Q","kind":"text"}}"#)).collect::<Vec<_>>().join(",");
            semio_framework_pack_json::from_json_str(&format!(r#"{{"id":"s-{page}","title":"S","blocks":[{blocks}]}}"#), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
        })
        .collect();
    let spec = crate::forms_snapshot_with_state(crate::FORMS_DOCUMENT_SCHEMA.into(), "long".into(), "1".into(), None, &steps);
    let (config, transient) = (FormsTryWindowConfig::default(), FormsTryWindowTransient::default());
    let mut work = SubmitWork::default();
    let mut turns = 1;
    let (emit, _) = loop {
        match work.advance(&spec, &config, &transient, "revision-a", false, &[]).unwrap() {
            Some(submitted) => break submitted,
            None => turns += 1,
        }
    };
    work.retire();
    assert!(turns > 4 && turns <= SubmitWork::work_items(&spec), "{turns}");
    assert_eq!(emit.artifact_mutations.len(), 1);
    let applied = protocol::apply_diff_cold(emit.artifact_mutations[0].diff(&spec).diff(), &spec).expect("valid mutation diff");
    assert_eq!(applied.responses[0].answers.len(), 4 * SUBMIT_QUESTIONS_PER_TURN);
}

#[test]
fn a_second_submission_waits_until_the_running_one_is_released() {
    let (mut first, mut second) = (SubmitWork::default(), SubmitWork::default());
    assert!(first.claim("claim-app", "window") && first.claim("claim-app", "window"));
    assert!(!second.claim("claim-app", "window"));
    assert!(SubmitWork::default().claim("claim-app", "other-window"));
    first.retire();
    assert!(second.claim("claim-app", "window"));
}
