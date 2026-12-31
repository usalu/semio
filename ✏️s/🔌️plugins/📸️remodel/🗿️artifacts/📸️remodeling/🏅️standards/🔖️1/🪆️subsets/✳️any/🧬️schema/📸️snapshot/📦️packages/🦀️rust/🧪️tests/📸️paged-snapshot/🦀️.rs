//! 📸️ The original paged Pack preserves authored camera, keyed media, inline and referenced reconstruction facts.

use pack::snapshot::ArtifactPack;
use semio_framework_test_original_snapshot_owners::{original_grant, with_decoding};
use semio_framework_value::{NativeDecodeControl, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkPoll};
use semio_os_kernel as store;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{
    remodeling_mesh_content_handle, RemodelingComponent, RemodelingComponentAssembly, RemodelingComponentInstance, REMODELING_COMPONENT_ASSEMBLY_SCHEMA, ByteBuffer, CameraPose, DenseCloud, Float32Buffer, FramePrior, FrameRef, MediaKind, MediaStream,
    RemodelingDurableArtifact, RemodelingSnapshot, SparseCloud, ThumbnailBinding,
};
use store::os_store::serialization::{ArtifactStoreSnapshot, PagedSnapshotAction};

#[test]
fn paged_pack_preserves_selected_shot_and_both_reconstruction_buffer_shapes() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️scene.json")).unwrap();
    let text = |key: &str| law[key].as_str().unwrap().to_owned();
    let photo = text("photo");
    let cloud = text("cloud");
    let pose = serde_json::from_value(law["pose"].clone()).unwrap();
    let inline = serde_json::from_value(law["inline"].clone()).unwrap();
    let length = law["chunkByteCount"].as_u64().unwrap() as usize;
    let byte = law["chunkByte"].as_u64().unwrap() as u8;
    let mut snapshot = RemodelingSnapshot { id: text("document"), ..Default::default() };
    snapshot.streams.push(MediaStream {
        id: text("stream"), name: text("stream"), kind: MediaKind::ImageSequence,
        camera_id: None, sync_offset_ms: 0.0, fps_hint: 0.0, source: None,
        frames: vec![FrameRef { index: 0, timestamp_ms: 0.0, asset_id: photo.clone() }],
    });
    snapshot.results.trajectory = Some(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraTrajectory { poses: vec![
        semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraPosePreview {
            camera_id: "opaque-camera-0".into(),
            capture: Some(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture { stream_id: text("stream"), frame_index: 0, asset_id: text("photo") }),
            ..Default::default()
        },
    ] });
    snapshot.frame_priors.push(FramePrior {
        asset_id: photo.clone(), file_name: photo, pose: Some(CameraPose {
            position: pose, position_fixed: true, ..Default::default()
        }), ..Default::default()
    });
    snapshot.results.sparse = Some(SparseCloud {
        points: Float32Buffer::Inline { values: inline }, colors: None,
    });
    snapshot.results.dense = Some(DenseCloud {
        positions: Float32Buffer::Content { content_id: cloud.clone(), chunk_count: 1 }, ..Default::default()
    });
    snapshot.durable_artifacts.cold_insert(cloud, RemodelingDurableArtifact {
        kind: "sparse".into(), mime: None, width: 0, height: 0, chunks: vec![ByteBuffer(vec![byte; length])],
    });
    snapshot.thumbnail_bindings.cold_insert(text("thumbnailSource"), ThumbnailBinding {
        source_content_id: text("thumbnailSource"), recipe: text("thumbnailRecipe"),
        blob: None, failure: Some(text("thumbnailFailure")),
    });


    let assembly = &law["assembly"];
    let components = assembly["components"].as_array().unwrap().iter().map(|name| {
        let id = name.as_str().unwrap();
        let mut positions = vec![0];
        let mut triangles = vec![3];
        for v in assembly["positions"].as_array().unwrap() { positions.extend((v.as_f64().unwrap() as f32).to_le_bytes()); }
        for v in assembly["triangles"].as_array().unwrap() { triangles.extend((v.as_u64().unwrap() as u32).to_le_bytes()); }
        snapshot.durable_artifacts.cold_insert(id.into(), RemodelingDurableArtifact {
            kind: "mesh".into(), mime: None, width: 0, height: 0, chunks: vec![ByteBuffer(positions), ByteBuffer(triangles)],
        });
        RemodelingComponent { id: id.into(), name: id.into(), mesh: remodeling_mesh_content_handle(id, 2) }
    }).collect();
    let instances = assembly["instances"].as_array().unwrap().iter().map(|name| {
        let id = name.as_str().unwrap();
        let component_id = id.split_once('-').unwrap().1;
        RemodelingComponentInstance { id: id.into(), component_id: component_id.into(), translation: [0.0; 3], rotation_wxyz: [1.0, 0.0, 0.0, 0.0], scale: [1.0; 3] }
    }).collect();
    snapshot.component_assembly = Some(RemodelingComponentAssembly { schema: REMODELING_COMPONENT_ASSEMBLY_SCHEMA.into(), components, instances });
    let cases = assembly["invalid"].as_array().unwrap().iter().map(|case| {
        let mut invalid = snapshot.clone();
        let assembly_state = invalid.component_assembly.as_mut().unwrap();
        match case.as_str().unwrap() {
            "duplicate-component" => assembly_state.components[1].id = assembly_state.components[0].id.clone(),
            "duplicate-instance" => assembly_state.instances[1].id = assembly_state.instances[0].id.clone(),
            "missing-component" => assembly_state.instances[0].component_id = "missing".into(),
            "invalid-transform" => assembly_state.instances[0].rotation_wxyz = [0.0; 4],
            "mesh-index" => {
                let mesh = invalid.durable_artifacts.get_mut("window").unwrap();
                mesh.chunks[1].0[9..13].copy_from_slice(&(assembly["badIndex"].as_u64().unwrap() as u32).to_le_bytes());
            }
            _ => panic!("unknown assembly fault"),
        }
        (invalid, false)
    });
    for (scene, valid) in std::iter::once((snapshot.clone(), true)).chain(cases) {
        check_paged_pack(&scene, valid, &law);
    }
}

fn check_paged_pack(snapshot: &RemodelingSnapshot, valid: bool, law: &serde_json::Value) {
    let bytes = snapshot.encode_pack();
    let cold = RemodelingSnapshot::decode_pack(&bytes);
    assert_eq!(cold.as_ref().ok(), valid.then_some(snapshot));
    let source = semio_framework_value::paged::PagedBytes::<{ isize::MAX as usize }>::try_from_slice(&bytes).unwrap();
    let cuts = law["cancelAfter"].as_array().unwrap().iter().map(|value| Some(value.as_u64().unwrap() as usize));
    for cut in cuts.filter(|_| valid).chain(std::iter::once(None)) {
        with_decoding(|owner| {
            const BODY: usize = 4096;
            const WORK: u64 = 1 << 20;
            let grant = original_grant();
            let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
            let birth = |native: &NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>| {
                RemodelingSnapshot::admit_paged_snapshot(&source, store::PackLimits::default(), native, effect)
            };
            let denied = owner.native().with_effect(denied, 1, |native, effect| birth(native, effect)).unwrap().unwrap();
            assert!(denied.result.unwrap().is_none());
            assert_eq!(denied.work, 0);
            let accepted = owner.native().with_effect(grant, 1, |native, effect| birth(native, effect)).unwrap().unwrap();
            let (mut receiver, progress) = accepted.result.unwrap().unwrap();
            owner.record_progress(progress).unwrap();
            let mut output = None;
            assert_eq!(receiver.take_into(&mut output, grant).unwrap(), RetainedCloneProgress::default());
            let mut refused = false;
            for _ in 0..cut.unwrap_or(100_000) {
                if receiver.is_ready() { break; }
                let poll = match receiver.select_advance(&source, BODY, WORK).unwrap() {
                    PagedSnapshotAction::Local { work } => owner.native().with_effect(grant, work, |native, effect| {
                        receiver.step_local(&source, native, BODY, effect)
                    }).unwrap().unwrap(),
                    PagedSnapshotAction::Nested { work, .. } => receiver.step_nested(&source, owner.native(), BODY, work, grant),
                };
                if let RetainedWorkPoll::Complete(turn) = poll {
                    match turn.result {
                        Ok(progress) => owner.record_progress(progress).unwrap(),
                        Err(error) => {
                            assert!(!valid, "{error:?}");
                            assert_eq!(error.primary.as_ref().map(|cause| cause.kind), Some(semio_framework_value::ValueRefusalKind::InvalidValue));
                            owner.record_progress(error.progress).unwrap();
                            refused = true;
                            break;
                        }
                    }
                }
            }
            assert_eq!(refused, !valid);
            assert_eq!(receiver.is_ready(), valid && cut.is_none());
            if valid && cut.is_none() {
                owner.record_progress(receiver.take_into(&mut output, grant).unwrap()).unwrap();
                assert_eq!(output.as_ref(), Some(snapshot));
            }
            for _ in 0..100_000 {
                if receiver.terminal_is_empty() { break; }
                let poll = owner.native().with_effect(grant, WORK, |_, effect| receiver.close_step(effect)).unwrap().unwrap();
                if let RetainedWorkPoll::Complete(turn) = poll { owner.record_progress(turn.result.unwrap().progress()).unwrap(); }
            }
            assert!(receiver.terminal_is_empty());
            let released_bytes = std::mem::size_of_val(receiver.as_ref());
            let progress = owner.native().with_effect(grant, 1, |_, effect| {
                assert!(effect.performed(1).unwrap());
                drop(receiver);
                RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() }
            }).unwrap().unwrap();
            owner.record_progress(progress).unwrap();
        });
    }
}
