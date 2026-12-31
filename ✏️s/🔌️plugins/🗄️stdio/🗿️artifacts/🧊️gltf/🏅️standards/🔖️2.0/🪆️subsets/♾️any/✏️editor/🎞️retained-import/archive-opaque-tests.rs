//! 🧪️ Retained Open keeps opaque-chunk provenance across package assembly.
use super::file_work::FileWork;
use crate::editor::gltf::{GltfAnyEditCommand, GltfAnyEditor};
use crate::viewer::gltf::surface::config::GltfViewConfig;
use semio_framework_value::DslValue;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandSnapshotRead, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::{AppOperationContext, ArtifactInstanceOperationOwnerAliasRetirement, ArtifactInstanceOperationOwnerHandle, EditorApp, HistoryView, plugin_app_close_prelude::EmptyArtifactInstanceOperationOwner};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfSnapshot, GltfSourceForm};

#[test]
fn retained_open_reports_opaque_provenance_for_archive_and_reused_direct_glb() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("archive-opaque-fixture.json")).unwrap();
    let epoch = fixture["epoch"].as_u64().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let owner = ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));
        let mut caller = OriginalWorkFixture::new();
        let grant = OriginalWorkFixture::stock();
        let mut command = GltfAnyEditCommand::Run { tool: "gltfImportFiles".into(), args: DslValue::object([
            ("name".into(), DslValue::String(case["file"].as_str().unwrap().into())),
            ("payload".into(), DslValue::String(case["payload"].as_str().unwrap().into())),
        ]) };
        let mut work = FileWork::default();
        for _ in 0..10_000 {
            if caller.work_turn(grant, 4096, |cx| { cx.bind_original_source_epoch(epoch)?; work.receive_original_command(&mut command, cx) }).unwrap() { break; }
        }
        let snapshot = GltfSnapshot::default();
        let config = GltfViewConfig::default();
        let history = HistoryView::empty();
        let interaction = protocol::InteractionState::default();
        let hover = semio_plugin::app::InteractionHoverState::new();
        let operation = AppOperationContext { app_instance_id: 7, parent_document_id: "opaque-test".into(), operation_id: 2, generation: 1, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: String::new() };
        let mut package_stage = false;
        let mut archive_stage = false;
        for _ in 0..100_000 {
            if work.assembled_snapshot().is_some() { break; }
            let input = ArtifactCommandInputs::<EditorApp<GltfAnyEditor>> {
                command: &command, snapshot: &snapshot, snapshot_owner: None,
                snapshot_read: ArtifactCommandSnapshotRead::unavailable(&operation), config: &config,
                history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation,
            };
            let step = caller.work_turn(grant, 4096, |cx| { cx.bind_original_source_epoch(epoch)?; work.step_with_instance_owner(&input, Some(&owner), cx) }).unwrap();
            match step {
                ArtifactCommandWorkStep::Progress { stage, .. } | ArtifactCommandWorkStep::Pending { stage, .. } => {
                    package_stage |= stage == "gltf-import-resource-package";
                    archive_stage |= stage.starts_with("gltf-import-archive-");
                }
                _ => panic!("{} completed before a snapshot", case["name"]),
            }
        }
        let result = work.assembled_snapshot().unwrap_or_else(|| panic!("{} did not assemble", case["name"]));
        assert_eq!(result.source_form, GltfSourceForm::Glb);
        assert_eq!(result.omitted_opaque_glb_chunks, case["omittedOpaqueGlbChunks"].as_bool().unwrap(), "{}", case["name"]);
        let expected: Vec<u8> = case["buffer"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        assert_eq!(result.buffers.first(), Some(&expected));
        assert!(archive_stage, "{} must use package assembly", case["name"]);
        if case["route"] == "reuse" {
            assert!(package_stage, "direct glb must enter package fallback after receiving its JSON");
            let root = semio_framework_io_base64::base64_standard_decode(case["rootBase64"].as_str().unwrap()).unwrap();
            assert_eq!(result.buffers.get(1), Some(&root));
        }
        caller.cancel().cancel_now();
        for _ in 0..100_000 {
            if work.terminal_is_empty() { break; }
            caller.turn(grant, |cx| { cx.bind_original_source_epoch(epoch)?; work.close_step(cx)?; Ok(()) }).unwrap();
        }
        assert!(work.terminal_is_empty());
        caller.retire_owned(command, grant);
        let mut alias = ArtifactInstanceOperationOwnerAliasRetirement::new(owner);
        for _ in 0..100_000 {
            if alias.terminal_is_empty() { break; }
            caller.turn(grant, |cx| { alias.step(cx, grant).map_err(semio_framework_job::OriginalTurnFailure::from)?; Ok(()) }).unwrap();
        }
        assert!(alias.terminal_is_empty());
        caller.finish();
    }
}
