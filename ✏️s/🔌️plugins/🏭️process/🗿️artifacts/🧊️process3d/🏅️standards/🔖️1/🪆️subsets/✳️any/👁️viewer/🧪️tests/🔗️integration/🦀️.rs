use semio_s_artifact_process_process3d_viewer::{create_process3d_viewer, Process3dViewer};

/// 🧱️ The largest escape-heavy timeline a loadable document holds: its escaped JSON stays under the clipboard ceiling, so a
/// loadable document never reaches `clipboard.copy.too-large` (its exact boundary is the encoder law in the unit tests).
/// The store opens one member envelope of at most `ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES` (about 484 encoded bytes per
/// 256-byte escape-heavy step against 1,702 JSON bytes, a 3.5 times expansion) and the Process host admits half of it as retained
/// snapshot bytes, so 250 steps (about 117 KB retained, 121 KB encoded, 425 KB JSON) is a loadable document.
#[semio_framework_async_macros::async_test]
async fn viewer_retained_copy_publishes_largest_loadable_timeline_within_the_clipboard_limit() {
    check_mounted_copy_escape_heavy_timeline(LARGEST_LOADABLE_STEPS).await;
}

const LARGEST_LOADABLE_STEPS: usize = 250;

/// 🚫️ A member envelope beyond the store's maximum is refused up front with its typed, localized error instead of being
/// admitted and left to spin: the 660-step escape-heavy timeline fits the old 512 KiB host bound but not the store's.
#[semio_framework_async_macros::async_test]
async fn viewer_large_timeline_beyond_the_store_member_maximum_is_refused_by_the_host_envelope() {
    let label = "\u{1}".repeat(semio_s_artifact_process_process3d_host::PROCESS3D_DOCUMENT_TEXT_BYTES);
    let steps: Vec<semio_s_artifact_process_process3d_model::snapshot::ProcessStep> = (0..660).map(|index| semio_s_artifact_process_process3d_model::snapshot::ProcessStep {
        id: format!("s{index:04}"), input: "stock".into(), label: label.clone(), enabled: false, origin: None,
        measure: semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Drill { radius: 0.125, depth: 0.5, pose: semio_s_artifact_process_process3d_model::snapshot::Pose::default() },
    }).collect();
    let mut scene = semio_s_artifact_process_process3d_model::snapshot::ProcessWorkingScene::default();
    scene.steps = steps;
    let document = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_to_snapshot(&scene, semio_s_artifact_process_process3d_model::snapshot::Workshop::default());
    assert!(semio_s_artifact_process_process3d_host::process3d_document_bytes(&document).is_err());
}

/// 🌉️ A mounted timeline can copy more than one 256 KiB transport envelope.
#[semio_framework_async_macros::async_test]
async fn viewer_retained_copy_publishes_large_valid_timeline() {
    check_mounted_copy_escape_heavy_timeline(200).await;
}

async fn check_mounted_copy_escape_heavy_timeline(step_count: usize) {
    use semio_os_kernel::snapshot::ArtifactDsl;
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, dispatch_fixture_action, fixture_identity, load_document_text, meta, new_app_with_registry_and_members, settle_registered_typed_operation, with_document_view, OriginalFixtureScope};
    use semio_plugin::{PluginApp, ViewerApp};
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_to_snapshot, Pose, Process3dSnapshot, ProcessMeasure, ProcessStep, ProcessWorkingScene, Workshop};
    let label = "\u{1}".repeat(semio_s_artifact_process_process3d_host::PROCESS3D_DOCUMENT_TEXT_BYTES);
    let steps: Vec<ProcessStep> = (0..step_count).map(|index| ProcessStep {
        id: format!("s{index:04}"), input: "stock".into(), label: label.clone(), enabled: false, origin: None,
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
    assert!(independent_json.len() <= limit);
    let expected_fragment = semio_s_artifact_process_process3d_model::clipboard::copy_fragment(&document.step_payloads).unwrap();
    assert!(expected_fragment.dsl_text.len() <= limit);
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
    let result = settled.expect("large Copy settlement");
    let mut writes = result.effects.iter().filter_map(|effect| match effect {
        semio_plugin::kernel::Effect::ClipboardWrite { fragment } => Some(fragment), _ => None,
    });
    let fragment = writes.next().expect("large Copy effect");
    assert_eq!(fragment.dsl_text, expected_fragment.dsl_text);
    assert_eq!(fragment.schema, expected_fragment.schema);
    assert!(writes.next().is_none());
    if let Some(output) = std::env::var_os("SEMIO_PROCESS_COPY_ARCHIVE_FIXTURES_DIR") {
        let output = std::path::PathBuf::from(output);
        let archive = app.document_archive().await.expect("export the mounted Process document");
        let bytes = semio_os_kernel::os_spr::encode_document_archive_bytes(&archive).expect("encode Process document archive");
        std::fs::write(output.join(format!("process-copy-{step_count}.semio-archive")), bytes).expect("write Process browser archive fixture");
        std::fs::write(output.join(format!("process-copy-{step_count}.json")), &expected_fragment.dsl_text).expect("write expected Process clipboard text");
    }
    close_registered_fixture_app(&mut app, policy, scope.cx()).expect("viewer close");
}
