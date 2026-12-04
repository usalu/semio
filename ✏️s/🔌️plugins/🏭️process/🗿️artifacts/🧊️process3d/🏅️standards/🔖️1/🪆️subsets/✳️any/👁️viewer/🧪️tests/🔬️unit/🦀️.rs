use super::*;

#[semio_framework_async_macros::async_test]
async fn create_process3d_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_process3d_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, PROCESS3D_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<Process3dViewer as ArtifactViewer>::DIALECT, PROCESS3D_DIALECT);
}

/// 📋️ LAW: viewer copy emits all steps in document order, including disabled steps, in the shared editor format.
#[test]
fn viewer_copy_emits_the_complete_ordered_timeline() {
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_to_snapshot, Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📋️clipboard.json")).unwrap();
    let steps = fixture["steps"].as_array().unwrap().iter().map(|row| ProcessStep {
        id: row["id"].as_str().unwrap().into(), label: row["label"].as_str().unwrap().into(), enabled: row["enabled"].as_bool().unwrap(), origin: None,
        measure: ProcessMeasure::Drill { radius: 0.02, depth: row["depth"].as_f64().unwrap(), pose: Pose::default() },
    }).collect();
    let snapshot = process_working_scene_to_snapshot(&ProcessWorkingScene { steps, ..Default::default() }, Default::default());
    let history = semio_plugin::HistoryView::empty();
    let config = NoConfig::default();
    let state = Default::default();
    let doc = ArtifactView::new(&snapshot, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let emit = semio_plugin::app::viewer_copy_emit::<Process3dViewer>(&doc, &cfg, &state).expect("viewer copy");
    assert!(emit.artifact_mutations.is_empty() && emit.config_mutations.is_empty());
    let [semio_plugin::kernel::Effect::ClipboardWrite { fragment }] = emit.effects.as_slice() else { panic!("one clipboard write") };
    assert_eq!(Some(fragment.media_type), <Process3dViewer as ArtifactViewer>::clipboard_media_type());
    assert_eq!(fragment.schema, fixture["schema"].as_str().unwrap());
    assert_eq!(fragment.source_app, "process3d");
    assert!(fragment.pack_bytes.is_none());
    let json: serde_json::Value = serde_json::from_str(&fragment.dsl_text).expect("clipboard JSON");
    let rows = json.as_array().unwrap();
    assert_eq!(rows.len(), 3);
    for (row, expected) in rows.iter().zip(fixture["steps"].as_array().unwrap()) {
        assert_eq!(row["id"], expected["id"]);
        assert_eq!(row["label"], expected["label"]);
        assert_eq!(row["enabled"], expected["enabled"]);
        assert_eq!(row["measure"]["depth"], expected["depth"]);
    }
    let empty = process_working_scene_to_snapshot(&ProcessWorkingScene::default(), Default::default());
    let empty_doc = ArtifactView::new(&empty, &history);
    let error = semio_plugin::app::viewer_copy_emit::<Process3dViewer>(&empty_doc, &cfg, &state).err().expect("empty copy refused");
    assert_eq!(error.code.as_str(), "clipboard.copy.empty-selection");
}



/// 🧮️ The synchronous clipboard formatter preserves the independently specified compact wire bytes.
#[test]
fn viewer_copy_matches_independent_compact_wire_fixture() {
    use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessMeasure, ProcessStep, StepOrigin, WorkingSolid};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📋️retained-copy.json")).unwrap();
    let pose = Pose { position: [0.5, 1.5, 2.5], axis: [0.5, 1.5, 2.5], angle: 0.5 };
    let steps = vec![
        ProcessStep { id: "α\n".into(), label: "Cut \"é\"".into(), enabled: false, origin: Some(StepOrigin { machine_id: "m1".into(), capability_id: "c1".into() }), measure: ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.5, depth: 1.5, height: 2.5 }, pose: pose.clone() } },
        ProcessStep { id: "b".into(), label: "Drill".into(), enabled: true, origin: None, measure: ProcessMeasure::Drill { radius: 0.5, depth: 1.5, pose } },
    ];
    let fragment = semio_s_artifact_process_process3d_model::clipboard::copy_fragment(&steps).expect("clipboard fragment");
    let expected = fixture["expectedCompactJson"].as_str().unwrap();
    assert_eq!(expected.len(), 418);
    assert_eq!(fragment.dsl_text, expected);
    assert_eq!(fragment.schema, fixture["schema"].as_str().unwrap());
    assert_eq!(fragment.source_app, fixture["sourceApp"].as_str().unwrap());
    assert_eq!(serde_json::from_str::<serde_json::Value>(&fragment.dsl_text).unwrap(), fixture["steps"]);
}

/// 📨️ Forwarded window facts settle on the mounted Viewer without changing its document or history.
#[semio_framework_async_macros::async_test]
async fn viewer_host_events_preserve_document_and_history() {
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, dispatch_fixture_action, fixture_identity, meta, new_app_with_registry_and_members, with_document_view, OriginalFixtureScope};
    use semio_plugin::{PluginApp, ViewerApp};

    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut scope = OriginalFixtureScope::admit();
    let mut identity = fixture_identity();
    let mut app = new_app_with_registry_and_members::<ViewerApp<Process3dViewer>, semio_s_artifact_stdio_semio::SemioMembers>(
        || semio_plugin::App { definition: create_process3d_viewer(), examples: Vec::new() },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),
        policy,
        &mut identity,
    ).await;
    let actor = meta("local");
    app.bind_instance_id(actor.instance_id).await;
    let before = with_document_view(&mut app, |view| (view.snapshot.clone(), view.history.commands.len())).await.expect("viewer document");

    for kind in ["blur", "captureLost", "retiring"] {
        let args = semio_framework::DslValue::from(&serde_json::json!({ "windowId": workpiece::PROCESS3D_VIEW_WINDOW_MAIN, "kind": kind }));
        let result = dispatch_fixture_action(&mut app, semio_framework::HOST_EVENT_ACTION_ID, Some(args), &actor, &mut identity, scope.cx(), policy.maintenance).await.unwrap_or_else(|fault| panic!("{kind}: {fault:?}"));
        assert!(result.mutations.is_empty(), "{kind}");
    }
    let args = semio_framework::DslValue::from(&serde_json::json!({ "windowId": workpiece::PROCESS3D_VIEW_WINDOW_MAIN, "kind": "unknown" }));
    let refused = dispatch_fixture_action(&mut app, semio_framework::HOST_EVENT_ACTION_ID, Some(args), &actor, &mut identity, scope.cx(), policy.maintenance).await;
    assert_eq!(refused.err().and_then(|failure| failure.primary_fault().map(|fault| fault.code.clone())), Some(semio_framework::FaultCode::new("hostEvent.invalid")));
    let after = with_document_view(&mut app, |view| (view.snapshot.clone(), view.history.commands.len())).await.expect("viewer document");
    assert_eq!(after, before);

    let args = semio_framework::DslValue::from(&serde_json::json!({ "commandId": "shell.panelToggle", "label": { "en": "Toggle panel", "de": "Panel umschalten" } }));
    let admitted = dispatch_fixture_action(&mut app, "noteShellCommand", Some(args), &actor, &mut identity, scope.cx(), policy.maintenance).await.expect("shell note admission");
    let settled = semio_plugin::app::settle_framework_reserved_admission(&mut app, admitted, scope.cx()).await.expect("shell note settlement");
    assert!(settled.mutations.is_empty());
    let patch = app.render_ctx().history_patch(true).await.expect("history patch");
    let row = patch.upserts.iter().find(|row| row.action_id == "shell.panelToggle").expect("shell note appears in Viewer history");
    assert_eq!(row.label.resolve(semio_plugin::Terminology::Native, semio_plugin::Locale::En), "Toggle panel");
    assert_eq!(row.label.resolve(semio_plugin::Terminology::Native, semio_plugin::Locale::De), "Panel umschalten");
    let snapshot = with_document_view(&mut app, |view| view.snapshot.clone()).await.expect("viewer document");
    assert_eq!(snapshot, before.0);
    close_registered_fixture_app(&mut app, policy, scope.cx()).expect("viewer close");
}

fn borrowed_steps_json(steps: &Vec<semio_s_artifact_process_process3d_model::snapshot::ProcessStep>) -> String {
    use semio_framework_pack_json::{JsonBorrowedWriteCursor, JsonBorrowNoContext, JsonNativeSource};
    let source = JsonNativeSource { root: steps, context: &JsonBorrowNoContext };
    let mut writer = JsonBorrowedWriteCursor::new();
    writer.set_output_ceiling(semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES);
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 4 << 20, maximum_release_bytes: 4 << 20, maximum_depth: 64 };
    let mut live = |_| true;
    let mut control = semio_framework_value::NativeEncodeControl::new(4 << 20, &mut live);
    for _ in 0..100_000 {
        if let Some(text) = writer.step(&source, 16, &mut control, grant).expect("bounded borrowed JSON") { return text; }
    }
    panic!("borrowed JSON did not complete")
}

/// 🧮️ The borrowed projection matches the independent compact fixture and the synchronous formatter.
#[test]
fn viewer_borrowed_clipboard_matches_independent_wire_fixture() {
    use semio_s_artifact_process_process3d_model::snapshot::ProcessStep;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📋️retained-copy.json")).unwrap();
    let expected = fixture["expectedCompactJson"].as_str().unwrap();
    let steps: Vec<ProcessStep> = semio_framework_pack_json::from_json_str(expected, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(borrowed_steps_json(&steps), expected);
    assert_eq!(borrowed_steps_json(&steps), semio_s_artifact_process_process3d_model::clipboard::copy_fragment(&steps).unwrap().dsl_text);
    assert_eq!(serde_json::from_str::<serde_json::Value>(expected).unwrap(), fixture["steps"]);
}

/// 🧬️ Every Process measure and working-solid wire variant agrees with the existing formatter.
#[test]
fn viewer_borrowed_clipboard_preserves_all_wire_variants() {
    use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessMeasure, ProcessStep, StepOrigin, WorkingSolid};
    let solids = [
        WorkingSolid::Box { width: 0.5, depth: 1.5, height: 2.5 },
        WorkingSolid::Cylinder { radius: 0.25, height: 3.5 },
        WorkingSolid::Sphere { radius: 0.75 },
        WorkingSolid::ImportedMesh { mesh_url: "mesh:ä/\\\"".into() },
        WorkingSolid::ImportedSolid { brep_pack: "QkFS\\n".into() },
        WorkingSolid::Reference { reference_id: "ref-森林".into() },
    ];
    let pose = Pose { position: [-0.0, 1e-8, -2.5], axis: [0.0, 0.0, 1.0], angle: 0.125 };
    let mut steps = Vec::new();
    for (index, solid) in solids.into_iter().enumerate() {
        for measure in [ProcessMeasure::Cut { tool: solid.clone(), pose: pose.clone() }, ProcessMeasure::Attach { component: solid.clone(), pose: pose.clone() }] {
            steps.push(ProcessStep { id: format!("{index}-{}", steps.len()), label: "é\n\"".into(), enabled: index % 2 == 0, origin: (index % 2 == 0).then(|| StepOrigin { machine_id: "saw".into(), capability_id: "cut".into() }), measure });
        }
    }
    steps.push(ProcessStep { id: "drill".into(), label: "Drill".into(), enabled: true, origin: None, measure: ProcessMeasure::Drill { radius: 0.125, depth: 2.5, pose } });
    let expected = semio_s_artifact_process_process3d_model::clipboard::copy_fragment(&steps).unwrap().dsl_text;
    let actual = borrowed_steps_json(&steps);
    assert_eq!(actual, expected);
    let rows: serde_json::Value = serde_json::from_str(&actual).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 13);
    assert_eq!(rows[12]["measure"]["measure"], "drill");
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📋️retained-copy.json")).unwrap();
    assert_eq!(rows[12]["measure"]["measure"], fixture["measureKinds"][2]);
    for (index, kind) in fixture["solidKinds"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).enumerate() {
        assert_eq!(rows[index * 2]["measure"]["measure"], fixture["measureKinds"][0]);
        assert_eq!(rows[index * 2 + 1]["measure"]["measure"], fixture["measureKinds"][1]);
        assert_eq!(rows[index * 2]["measure"]["tool"]["kind"], kind);
        assert_eq!(rows[index * 2 + 1]["measure"]["component"]["kind"], kind);
    }
}


/// 🧵️ The source-bound encoder yields exact fixture bytes and closes every retained owner.
#[test]
fn viewer_retained_copy_encoder_matches_fixture_and_closes() {
    use semio_s_artifact_process_process3d_model::snapshot::ProcessStep;
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📋️retained-copy.json")).unwrap();
    let expected = fixture["expectedCompactJson"].as_str().unwrap();
    let steps: Vec<ProcessStep> = semio_framework_pack_json::from_json_str(expected, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut source = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut encoder = crate::copy_encoding::ProcessCopyEncoder::default();
    for _ in 0..100_000 {
        if encoder.is_ready() { break; }
        source.work_turn(grant, 64, |cx| encoder.advance(&steps, cx)).expect("original encoding turn");
    }
    assert!(encoder.is_ready());
    assert!(!encoder.is_oversize());
    let mut output = None;
    for _ in 0..100_000 {
        if output.is_some() { break; }
        source.turn(grant, |cx| encoder.take_text(&mut output, cx)).expect("funded text move");
    }
    let output = output.expect("encoded text");
    assert_eq!(output, expected);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&output).unwrap(), fixture["steps"]);
    encoder.begin_close();
    for _ in 0..100_000 {
        if encoder.terminal_is_empty() { break; }
        source.turn(grant, |cx| encoder.close_step(cx)).expect("paid encoder retirement");
    }
    assert!(encoder.terminal_is_empty());
    source.retire_owned(output, grant);
    source.finish();
}


/// 🔒️ A retained encoder cannot resume against another timeline owned by the same caller.
#[test]
fn viewer_retained_copy_encoder_rejects_changed_sequence() {
    use semio_s_artifact_process_process3d_model::snapshot::ProcessStep;
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📋️retained-copy.json")).unwrap();
    let expected = fixture["expectedCompactJson"].as_str().unwrap();
    let steps: Vec<ProcessStep> = semio_framework_pack_json::from_json_str(expected, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let other = steps.clone();
    let mut source = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut encoder = crate::copy_encoding::ProcessCopyEncoder::default();
    source.work_turn(grant, 64, |cx| encoder.advance(&steps, cx)).expect("bind original timeline");
    assert!(source.work_turn(grant, 64, |cx| encoder.advance(&other, cx)).is_err());
    assert!(!encoder.is_ready());
    encoder.begin_close();
    for _ in 0..100_000 {
        if encoder.terminal_is_empty() { break; }
        source.turn(grant, |cx| encoder.close_step(cx)).expect("paid encoder retirement");
    }
    assert!(encoder.terminal_is_empty());
    source.finish();
}

/// 🧹️ A retained Copy owner can close without publishing any output.
#[test]
fn viewer_retained_copy_work_closes_unpublished() {
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_plugin::plugin_app_close_prelude::semio_plugin_decl_app::tool_contract::ArtifactReservedWork;
    let mut source = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let mut work = crate::copy_work::ProcessCopyWork::default();
    work.begin_close();
    for _ in 0..100_000 {
        if work.terminal_is_empty() { break; }
        source.turn(grant, |cx| work.close_step(cx)).expect("paid retained Copy close");
    }
    assert!(work.terminal_is_empty());
    source.finish();
}

/// 📋️ The mounted retained Copy publishes the original timeline in editor-compatible form.
#[semio_framework_async_macros::async_test]
async fn viewer_retained_copy_publishes_the_original_timeline() {
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, dispatch_fixture_action, fixture_identity, meta, new_app_with_registry_and_members, settle_registered_typed_operation, with_document_view, OriginalFixtureScope};
    use semio_plugin::{PluginApp, ViewerApp};
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut scope = OriginalFixtureScope::admit();
    let mut identity = fixture_identity();
    let mut app = new_app_with_registry_and_members::<ViewerApp<Process3dViewer>, semio_s_artifact_stdio_semio::SemioMembers>(
        || semio_plugin::App { definition: create_process3d_viewer(), examples: Vec::new() },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity,
    ).await;
    let actor = meta("local");
    app.bind_instance_id(actor.instance_id).await;
    let steps = with_document_view(&mut app, |view| view.snapshot.step_payloads.clone()).await.expect("viewer document");
    assert!(!steps.is_empty());
    let expected = semio_s_artifact_process_process3d_model::clipboard::copy_fragment(&steps).unwrap();
    while app.take_typed_operation_ui_scope().is_some() {}
    let admitted = dispatch_fixture_action(&mut app, "copy", None, &actor, &mut identity, scope.cx(), policy.maintenance).await.expect("copy admission");
    let operation_id = admitted.output.get("operationId").and_then(semio_framework::DslValue::as_str).expect("operation id").parse::<u64>().expect("numeric operation id");
    let generation = admitted.output.get("generation").and_then(semio_framework::DslValue::as_str).expect("generation").parse::<u64>().expect("numeric generation");
    assert!(app.has_pending_typed_operations());
    let progress = app.tools.operation_progress_snapshot();
    assert_eq!(progress.len(), 1);
    assert_eq!((progress[0].tool_id.as_str(), progress[0].operation_id, progress[0].generation, progress[0].completed_units), ("copy", operation_id, generation, 0));
    assert_eq!(app.take_typed_operation_ui_scope(), Some(Process3dViewer::operation_progress_scope()));
    assert!(app.take_typed_operation_ui_scope().is_none());
    let settled = settle_registered_typed_operation(&mut app, actor.instance_id, policy, &mut identity, scope.cx()).await.expect("copy settlement");
    assert!(app.tools.operation_progress_snapshot().is_empty(), "completed Copy must retire its progress row");
    let writes: Vec<_> = settled.effects.iter().filter_map(|effect| match effect {
        semio_plugin::kernel::Effect::ClipboardWrite { fragment } => Some(fragment), _ => None,
    }).collect();
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].dsl_text, expected.dsl_text);
    assert_eq!(writes[0].schema, expected.schema);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&writes[0].dsl_text).unwrap().as_array().unwrap().len(), steps.len());
    close_registered_fixture_app(&mut app, policy, scope.cx()).expect("viewer close");
}


/// 🛑️ A mounted Viewer cancels its own live Copy and can copy again after retirement.
#[semio_framework_async_macros::async_test]
async fn viewer_retained_copy_cancel_targets_the_original_operation() {
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, dispatch_fixture_action, fixture_identity, meta, new_app_with_registry_and_members, settle_registered_typed_operation, with_document_view, OriginalFixtureScope};
    use semio_plugin::{PluginApp, ViewerApp};
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut scope = OriginalFixtureScope::admit();
    let mut identity = fixture_identity();
    let mut app = new_app_with_registry_and_members::<ViewerApp<Process3dViewer>, semio_s_artifact_stdio_semio::SemioMembers>(
        || semio_plugin::App { definition: create_process3d_viewer(), examples: Vec::new() },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity,
    ).await;
    let actor = meta("local");
    app.bind_instance_id(actor.instance_id).await;
    let before = with_document_view(&mut app, |view| (view.snapshot.clone(), view.history.commands.len())).await.expect("Viewer document");
    let expected = semio_s_artifact_process_process3d_model::clipboard::copy_fragment(&before.0.step_payloads).expect("booted Viewer steps");
    let cases: serde_json::Value = serde_json::from_str(include_str!("📋️copy-cancel.json")).unwrap();
    let mut prior = None;
    for case in cases.as_array().unwrap() {
        let admitted = dispatch_fixture_action(&mut app, "copy", None, &actor, &mut identity, scope.cx(), policy.maintenance).await.expect("live Copy admission");
        let read = |key| admitted.output.get(key).and_then(semio_framework::DslValue::as_str).expect(key).parse::<u64>().expect(key);
        let id = read("operationId");
        let generation = read("generation");
        assert_ne!(prior.replace(id), Some(id));
        assert!(app.has_pending_typed_operations());
        assert!(!admitted.requested_effects.iter().any(|effect| matches!(effect, semio_plugin::kernel::Effect::ClipboardWrite { .. })));
        if let Some(offset) = case["generationOffset"].as_u64() {
            let args = semio_framework::DslValue::from(&serde_json::json!({
                "operationId": format!("{id:016x}"),
                "generation": format!("{:016x}", generation.checked_add(offset).unwrap()),
            }));
            let result = dispatch_fixture_action(&mut app, "cancelTypedOperation", Some(args), &actor, &mut identity, scope.cx(), policy.maintenance).await;
            assert_eq!(result.is_err(), case["refused"].as_bool().unwrap(), "{case}");
        }
        let settlement = settle_registered_typed_operation(&mut app, actor.instance_id, policy, &mut identity, scope.cx()).await.expect("bounded Copy settlement");
        assert!(!app.has_pending_typed_operations());
        let writes: Vec<_> = settlement.effects.iter().filter_map(|effect| match effect {
            semio_plugin::kernel::Effect::ClipboardWrite { fragment } => Some(fragment), _ => None,
        }).collect();
        assert_eq!(writes.len(), case["writes"].as_u64().unwrap() as usize, "{case}");
        for fragment in writes { assert_eq!(fragment.dsl_text, expected.dsl_text); }
        let after = with_document_view(&mut app, |view| (view.snapshot.clone(), view.history.commands.iter().map(|row| (row.action_id.clone(), row.edit_id.clone())).collect::<Vec<_>>())).await.expect("Viewer document after Copy");
        assert_eq!(after.0, before.0);
        assert!(after.1[before.1..].iter().all(|(action, edit)| action == "copy" && edit.is_none()), "Copy must not add document edits: {case}");
        if case["generationOffset"].as_u64() == Some(1) {
            assert_eq!(after.1.len(), before.1 + 1, "settled Copy records its command after stale cancellation is refused");
        }
    }
    close_registered_fixture_app(&mut app, policy, scope.cx()).expect("Viewer close");
}

fn assert_copy_refusal(
    result: Result<semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt, semio_plugin::PluginLifecycleFailure>,
    expected: &str,
) {
    let fault = semio_framework_job::OriginalTurnFailure::from(result.err().expect("mounted Copy refusal"));
    assert_eq!(fault.primary_fault().expect("Copy fault code").code, semio_plugin::FaultCode::new(expected));
}

/// 🫙️ Mounted Copy refuses an empty document without publishing a clipboard effect.
#[semio_framework_async_macros::async_test]
async fn viewer_retained_copy_empty_timeline_refuses_without_clipboard_write() {
    use semio_os_kernel::snapshot::ArtifactDsl;
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, dispatch_fixture_action, fixture_identity, load_document_text, meta, new_app_with_registry_and_members, settle_registered_typed_operation, with_document_view, OriginalFixtureScope};
    use semio_plugin::{PluginApp, ViewerApp};
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut scope = OriginalFixtureScope::admit();
    let mut identity = fixture_identity();
    let mut app = new_app_with_registry_and_members::<ViewerApp<Process3dViewer>, semio_s_artifact_stdio_semio::SemioMembers>(
        || semio_plugin::App { definition: create_process3d_viewer(), examples: Vec::new() },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity,
    ).await;
    let actor = meta("local");
    app.bind_instance_id(actor.instance_id).await;
    let booted = app.document_text().await.expect("initial document text");
    let empty = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    let files = semio_os_kernel::os_store::text_format::ArtifactTextFiles { dsl: empty.print_dsl(), ops: booted.ops };
    load_document_text(&mut app, &files, &mut identity, scope.cx()).await.expect("load empty Process document");
    assert!(with_document_view(&mut app, |view| view.snapshot.step_payloads.is_empty()).await.expect("empty document"));
    let admitted = dispatch_fixture_action(&mut app, "copy", None, &actor, &mut identity, scope.cx(), policy.maintenance).await.expect("copy admission");
    assert!(!admitted.requested_effects.iter().any(|effect| matches!(effect, semio_plugin::kernel::Effect::ClipboardWrite { .. })));
    assert!(admitted.output.get("operationId").is_some());
    let refused = settle_registered_typed_operation(&mut app, actor.instance_id, policy, &mut identity, scope.cx()).await;
    assert_copy_refusal(refused, "clipboard.copy.empty-selection");
    let drained = settle_registered_typed_operation(&mut app, actor.instance_id, policy, &mut identity, scope.cx()).await.expect("empty Copy retirement");
    assert!(!drained.effects.iter().any(|effect| matches!(effect, semio_plugin::kernel::Effect::ClipboardWrite { .. })));
    close_registered_fixture_app(&mut app, policy, scope.cx()).expect("viewer close");
}

/// 📏️ Original encoding accepts exactly the clipboard byte limit and refuses the next byte.
#[test]
fn viewer_retained_copy_encoder_enforces_exact_utf8_limit() {
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_s_artifact_process_process3d_model::snapshot::ProcessStep;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📋️retained-copy.json")).unwrap();
    let input = fixture["expectedCompactJson"].as_str().unwrap();
    let rows: Vec<ProcessStep> = semio_framework_pack_json::from_json_str(input, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let index = fixture["sizing"]["repeatedStepIndex"].as_u64().unwrap() as usize;
    let mut row = rows[index].clone();
    row.label.clear();
    let overhead = semio_framework_pack_json::to_json_string(&vec![row.clone()]).len();
    let limit = semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES;
    assert_eq!(fixture["maximumUtf8Bytes"].as_u64().unwrap() as usize, limit);
    for target in [limit, limit + 1] {
        let payload = target - overhead;
        row.label = "\0".repeat(payload / 6) + &"x".repeat(payload % 6);
        assert!(row.label.len() > semio_s_artifact_process_process3d_host::PROCESS3D_DOCUMENT_TEXT_BYTES);
        let steps = vec![row.clone()];
        let expected = semio_framework_pack_json::to_json_string(&steps);
        assert_eq!(expected.len(), target);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&expected).unwrap().as_array().unwrap().len(), 1);
        let mut source = OriginalWorkFixture::hosted(u64::MAX);
        let grant = OriginalWorkFixture::stock();
        let mut encoder = crate::copy_encoding::ProcessCopyEncoder::default();
        for _ in 0..300_000 {
            if encoder.is_ready() || encoder.is_oversize() { break; }
            source.work_turn(grant, 64, |cx| encoder.advance(&steps, cx)).expect("original boundary encoding turn");
        }
        if target == limit {
            assert!(encoder.is_ready());
            assert!(!encoder.is_oversize());
            let mut output = None;
            for _ in 0..100_000 {
                if output.is_some() { break; }
                source.turn(grant, |cx| encoder.take_text(&mut output, cx)).expect("funded boundary output");
            }
            let output = output.expect("exact-limit output");
            assert_eq!(output, expected);
            source.retire_owned(output, grant);
        } else {
            assert!(encoder.is_oversize());
            assert!(!encoder.is_ready());
        }
        encoder.begin_close();
        for _ in 0..100_000 {
            if encoder.terminal_is_empty() { break; }
            source.turn(grant, |cx| encoder.close_step(cx)).expect("paid encoder retirement");
        }
        assert!(encoder.terminal_is_empty());
        source.finish();
    }
}


/// 🧱️ A valid large timeline refuses mounted Copy when its escaped JSON exceeds the clipboard ceiling.
#[semio_framework_async_macros::async_test]
async fn viewer_retained_copy_large_valid_timeline_refuses_without_clipboard_write() {
    check_mounted_copy_escape_heavy_timeline(660, true).await;
}

/// 🌉️ A mounted timeline can copy more than one 256 KiB transport envelope.
#[semio_framework_async_macros::async_test]
async fn viewer_retained_copy_publishes_large_valid_timeline() {
    check_mounted_copy_escape_heavy_timeline(200, false).await;
}

async fn check_mounted_copy_escape_heavy_timeline(step_count: usize, expect_refusal: bool) {
    use semio_os_kernel::snapshot::ArtifactDsl;
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, dispatch_fixture_action, fixture_identity, load_document_text, meta, new_app_with_registry_and_members, settle_registered_typed_operation, with_document_view, OriginalFixtureScope};
    use semio_plugin::{PluginApp, ViewerApp};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_to_snapshot, Pose, Process3dSnapshot, ProcessMeasure, ProcessStep, ProcessWorkingScene, Workshop};
    let label = "\u{1}".repeat(semio_s_artifact_process_process3d_host::PROCESS3D_DOCUMENT_TEXT_BYTES);
    let steps: Vec<ProcessStep> = (0..step_count).map(|index| ProcessStep {
        id: format!("s{index:04}"), label: label.clone(), enabled: false, origin: None,
        measure: ProcessMeasure::Drill { radius: 0.125, depth: 0.5, pose: Pose::default() },
    }).collect();
    assert!(steps.iter().all(|step| step.label.len() <= semio_s_artifact_process_process3d_host::PROCESS3D_DOCUMENT_TEXT_BYTES));
    assert_eq!(steps.iter().map(|step| &step.id).collect::<std::collections::BTreeSet<_>>().len(), step_count);
    let mut scene = ProcessWorkingScene::default();
    scene.steps = steps;
    let document = process_working_scene_to_snapshot(&scene, Workshop::default());
    let measured = semio_s_artifact_process_process3d_host::process3d_document_bytes(&document).expect("timeline satisfies the Process host envelope");
    assert!(measured <= semio_s_artifact_process_process3d_host::PROCESS3D_DOCUMENT_MAXIMUM_BYTES);
    let independent: Vec<serde_json::Value> = document.step_payloads.iter().map(|step| serde_json::json!({
        "id": step.id, "label": step.label, "enabled": step.enabled,
        "measure": { "measure": "drill", "radius": 0.125, "depth": 0.5,
            "pose": { "position": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0], "angle": 0.0 } }
    })).collect();
    let independent_json = serde_json::to_vec(&independent).expect("independent clipboard JSON");
    let limit = semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES;
    assert!(independent_json.len() > 256 * 1024);
    assert_eq!(independent_json.len() > limit, expect_refusal);
    let expected_fragment = semio_s_artifact_process_process3d_model::clipboard::copy_fragment(&document.step_payloads).unwrap();
    assert_eq!(expected_fragment.dsl_text.len() > limit, expect_refusal);
    let dsl = document.print_dsl();
    let decoded = Process3dSnapshot::parse_dsl(&dsl).expect("large document text round trip");
    assert_eq!(decoded.step_payloads, document.step_payloads);

    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut scope = OriginalFixtureScope::admit();
    let mut identity = fixture_identity();
    let mut app = new_app_with_registry_and_members::<ViewerApp<Process3dViewer>, semio_s_artifact_stdio_semio::SemioMembers>(
        || semio_plugin::App { definition: create_process3d_viewer(), examples: Vec::new() },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity,
    ).await;
    let actor = meta("local");
    app.bind_instance_id(actor.instance_id).await;
    let booted = app.document_text().await.expect("initial document text");
    let files = semio_os_kernel::os_store::text_format::ArtifactTextFiles { dsl, ops: booted.ops };
    let cx = scope.cx();
    if let Err(failure) = load_document_text(&mut app, &files, &mut identity, cx).await {
        let diagnostic = semio_plugin::artifact_app_laws::fixture_document_load_diagnostic(&app, cx);
        panic!("load valid large Process document: {failure:?}; {diagnostic}");
    }
    assert_eq!(with_document_view(&mut app, |view| view.snapshot.step_payloads.len()).await.expect("loaded document"), step_count);
    let admitted = dispatch_fixture_action(&mut app, "copy", None, &actor, &mut identity, scope.cx(), policy.maintenance).await.expect("copy admission");
    assert!(!admitted.requested_effects.iter().any(|effect| matches!(effect, semio_plugin::kernel::Effect::ClipboardWrite { .. })));
    assert!(admitted.output.get("operationId").is_some());
    let settled = settle_registered_typed_operation(&mut app, actor.instance_id, policy, &mut identity, scope.cx()).await;
    if expect_refusal {
        assert_copy_refusal(settled, "clipboard.copy.too-large");
        let drained = settle_registered_typed_operation(&mut app, actor.instance_id, policy, &mut identity, scope.cx()).await.expect("oversized Copy retirement");
        assert!(!drained.effects.iter().any(|effect| matches!(effect, semio_plugin::kernel::Effect::ClipboardWrite { .. })));
    } else {
        let result = settled.expect("large Copy settlement");
        let mut writes = result.effects.iter().filter_map(|effect| match effect {
            semio_plugin::kernel::Effect::ClipboardWrite { fragment } => Some(fragment), _ => None,
        });
        let fragment = writes.next().expect("large Copy effect");
        assert_eq!(fragment.dsl_text, expected_fragment.dsl_text);
        assert_eq!(fragment.schema, expected_fragment.schema);
        assert!(writes.next().is_none());
    }
    if let Some(output) = std::env::var_os("SEMIO_PROCESS_COPY_ARCHIVE_FIXTURES_DIR") {
        let output = std::path::PathBuf::from(output);
        let archive = app.document_archive().await.expect("export the mounted Process document");
        let bytes = semio_os_kernel::os_spr::encode_document_archive_bytes(&archive).expect("encode Process document archive");
        std::fs::write(output.join(format!("process-copy-{step_count}.semio-archive")), bytes).expect("write Process browser archive fixture");
        std::fs::write(output.join(format!("process-copy-{step_count}.json")), &expected_fragment.dsl_text).expect("write expected Process clipboard text");
    }
    close_registered_fixture_app(&mut app, policy, scope.cx()).expect("viewer close");
}
