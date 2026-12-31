//! 📷️ A terminal camera transfers its exact capture only after every allocation is admitted.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 4096, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 } }

#[test]
fn terminal_capture_waits_for_funded_reservation_and_key() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️camera.json")).unwrap();
    let entity = law["entity"].as_u64().unwrap();
    let mut product = ProductPreparation::new(0, Vec::new(), Vec::new(), false, Vec::new());
    product.pending_camera = Some(TerminalCamera { entity, source_row: 0, rotation_wxyz: [1.0, 0.0, 0.0, 0.0], translation: [0.0; 3] });
    let mut capture = Some(CameraCapture { stream_id: law["stream"].as_str().unwrap().into(), frame_index: law["frame"].as_u64().unwrap() as u32, asset_id: law["asset"].as_str().unwrap().into() });
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(903), Generation(1), grant(), || Some(1), u64::MAX, 1 << 20);
    caller.turn(grant(), |cx| {
        let (turn, _) = cx.with_original_effect(grant(), |_, effect| product.accept_camera(entity + 1, &mut capture, 1, effect))?.expect("mismatched turn");
        assert_eq!(turn.work, 0); assert!(turn.result.is_err()); assert!(capture.is_some()); Ok(())
    }).unwrap();
    let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant() };
    caller.turn(grant(), |cx| {
        let (turn, _) = cx.with_original_effect(denied, |_, effect| product.accept_camera(entity, &mut capture, 1, effect))?.expect("denied turn");
        assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), (false, Default::default())); assert!(capture.is_some()); Ok(())
    }).unwrap();
    for expected in [false, false, true] {
        caller.turn(grant(), |cx| {
            let (turn, work) = cx.with_original_effect(grant(), |_, effect| product.accept_camera(entity, &mut capture, 1, effect))?.expect("funded turn");
            let (ready, progress) = turn.result?; cx.consume_retained(progress)?; cx.consume_work(work); assert_eq!(ready, expected); Ok(())
        }).unwrap();
    }
    assert!(capture.is_none());
    assert_eq!(product.trajectory[0].camera_id, law["key"].as_str().unwrap());
    assert_eq!(product.trajectory[0].capture.as_ref().unwrap().asset_id, law["asset"].as_str().unwrap());
    let mut owner = ControlledRetirement::retain(product);
    for _ in 0..10_000 {
        if owner.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| { let demand = owner.selected_demand(grant().maximum_copy_bytes)?; semio_framework_job::close_original_retained_step(cx, demand, |loan| { let result = owner.step(loan); semio_framework_value::RetainedWorkOutcome { result, work: owner.last_turn_work() } })?; Ok(()) }).unwrap();
    }
    assert!(owner.terminal_is_empty()); caller.retire(grant());
}

#[test]
fn unplaced_warning_transfer_keeps_its_exact_owner_when_denied() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️camera.json")).unwrap();
    let entity = law["entity"].as_u64().unwrap();
    let mut product = ProductPreparation::new(0, Vec::new(), Vec::new(), false, Vec::new());
    product.phase = ProductPhase::QualityWarnings;
    product.warning_pending = Some((entity, 0));
    let mut warning = Some(format!("unplaced:{}:{}:{}:{}", law["stream"].as_str().unwrap().len(), law["stream"].as_str().unwrap(), law["frame"].as_u64().unwrap(), law["asset"].as_str().unwrap()));
    let original = warning.as_ref().unwrap().as_ptr();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(904), Generation(1), grant(), || Some(1), u64::MAX, 1 << 20);
    let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant() };
    caller.turn(grant(), |cx| {
        let (turn, _) = cx.with_original_effect(denied, |_, effect| product.accept_warning(entity, &mut warning, effect))?.expect("denied turn");
        assert_eq!(turn.result.unwrap(), None); assert_eq!(turn.work, 0); assert_eq!(warning.as_ref().unwrap().as_ptr(), original); Ok(())
    }).unwrap();
    caller.turn(grant(), |cx| {
        let (turn, work) = cx.with_original_effect(grant(), |_, effect| product.accept_warning(entity, &mut warning, effect))?.expect("funded turn");
        cx.consume_retained(turn.result?.expect("warning accepted"))?; cx.consume_work(work); Ok(())
    }).unwrap();
    assert!(warning.is_none()); assert_eq!(product.frame_notes[0].as_ptr(), original);
    assert_eq!(product.warning_frame, 1); assert!(product.warning_pending.is_none());
    let mut owner = ControlledRetirement::retain(product);
    for _ in 0..10_000 {
        if owner.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| { let demand = owner.selected_demand(grant().maximum_copy_bytes)?; semio_framework_job::close_original_retained_step(cx, demand, |loan| { let result = owner.step(loan); semio_framework_value::RetainedWorkOutcome { result, work: owner.last_turn_work() } })?; Ok(()) }).unwrap();
    }
    assert!(owner.terminal_is_empty()); caller.retire(grant());
}
