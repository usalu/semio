//! 📏️ The camera floor rejects only trajectories too large for one published tick.
use super::*;

#[test]
fn mandatory_pose_floats_alone_exceed_the_tick() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).unwrap();
    let tick = fixture["tickBytes"].as_u64().unwrap() as usize;
    let floor = fixture["floatsPerPose"].as_u64().unwrap() as usize * fixture["floatBytes"].as_u64().unwrap() as usize;
    assert_eq!(tick, semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX);
    assert_eq!(floor, CAMERA_POSE_WIRE_FLOOR);
    for rotation in fixture["quaternions"].as_array().unwrap() {
        let values = rotation.as_array().unwrap();
        let pose = CameraPosePreview { camera_id: String::new(), rotation_wxyz: std::array::from_fn(|i| values[i].as_f64().unwrap() as f32), translation: [0.0; 3], capture: None };
        let count = tick / floor + 1;
        let op = replace_trajectory(Some(CameraTrajectory { poses: vec![pose; count] }));
        let wire = protocol::OpBinary::encode_op(&op).expect("encode trajectory");
        assert!(wire.len() >= count * floor, "{} bytes for {count} poses", wire.len());
        assert!(wire.len() > tick);
    }
}

#[test]
fn frame_validation_is_a_localized_in_progress_step() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../🔣️.json")).unwrap();
    let reason = ReconstructionRunReason::ValidatingFrameIndices;
    let row = schema["x-semio-toolRun"]["reasons"].as_array().unwrap().iter().find(|row| row["id"] == reason.id()).unwrap();
    assert_eq!(row["code"].as_u64(), Some(u64::from(reason.code())));
    assert_eq!(reason.step_kind(), ToolRunStepKind::Info);
    for (field, locale) in [("en", semio_ui_locale::Locale::En), ("de", semio_ui_locale::Locale::De)] {
        assert_eq!(reason.template().resolve(semio_ui_locale::Terminology::Native, locale), row[field].as_str().unwrap());
    }
}

#[test]
fn frame_validation_close_denial_keeps_its_source() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_tool_run::ToolRunId;
    use semio_framework_value::RetainedCloneGrant;
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 128 };
    let mut scene = RemodelingSnapshot::default();
    scene.streams.push(Default::default());
    let source = Arc::new(scene);
    let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 905 }, [7; 32]);
    let mut job = ReconstructionRunJob::new(identity, Arc::clone(&source), None, 0);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(905), Generation(1), grant, || Some(1), u64::MAX, 1 << 20);
    caller.turn(grant, |cx| {
        let stream = &job.scene.as_ref().unwrap().streams[0];
        let (turn, work) = cx.with_original_effect(grant, |_, effect| FrameIndexAdmission::admit(stream, &mut job.frame_validation, effect))?.expect("admission turn");
        cx.consume_retained(turn.result?.expect("validation admitted"))?; cx.consume_work(work); Ok(())
    }).unwrap();
    job.begin_close();
    let required = job.next_close_copy_byte_demand().unwrap();
    assert!(required > 0);
    let denied = RetainedCloneGrant { maximum_copy_bytes: required - 1, ..grant };
    let turn = caller.refreshed_turn(denied, |cx| job.close_step(cx)).unwrap();
    assert_eq!(turn.progress(), RetainedCloneProgress::default());
    assert!(job.frame_validation.is_some() && job.auxiliary_retirement.is_none());
    assert!(Arc::ptr_eq(job.scene.as_ref().unwrap(), &source));
    for _ in 0..100_000 {
        if job.terminal_is_empty() { break; }
        caller.refreshed_turn(grant, |cx| job.close_step(cx)).unwrap();
    }
    assert!(job.terminal_is_empty()); assert_eq!(Arc::strong_count(&source), 1); caller.retire(grant);
}
