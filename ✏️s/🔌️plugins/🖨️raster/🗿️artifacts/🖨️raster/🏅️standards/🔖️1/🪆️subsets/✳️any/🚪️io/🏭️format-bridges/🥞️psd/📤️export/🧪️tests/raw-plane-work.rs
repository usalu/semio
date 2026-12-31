use super::*;
use semio_framework_job::{default_now_us, OriginalRetirementPump, RetainedCloneGrant};
use std::sync::Arc;

fn grant() -> RetainedCloneGrant { semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance }

#[test]
fn raw_plane_work_is_budgeted_source_bound_and_paid_closed() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("raw-plane-work.json")).unwrap();
    let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: 2, height: 2, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: serde_json::from_value(fixture["rgba"].clone()).unwrap() }], icc: None, metadata: Vec::new() };
    let snapshot = Arc::new(raster_document_from_semio_image(image, "plane-work", "Fixture").unwrap());
    let wrong = Arc::new(semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot());
    for channel in 0..4 {
        for budget in [1, 2, 3] {
            let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
            let admitted = turn.with_effect(|effect| PsdRawPlaneWork::admit(&snapshot, channel, 4, effect)).unwrap().unwrap().0;
            let (mut work, _) = admitted.result.unwrap().unwrap();
            let mut untouched = [0x55; 3];
            let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
            assert!(turn.with_effect(|effect| work.advance(&snapshot, &mut untouched, 0, effect)).unwrap().unwrap().0.result.unwrap().is_none());
            let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
            assert!(turn.with_effect(|effect| work.advance(&wrong, &mut untouched, 1, effect)).unwrap().unwrap().0.result.is_err());
            assert_eq!(untouched, [0x55; 3]);
            let mut output = Vec::new(); let mut rows = Vec::new();
            loop {
                let mut chunk = [0x55; 3];
                let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
                let step = turn.with_effect(|effect| work.advance(&snapshot, &mut chunk, budget, effect)).unwrap().unwrap().0.result.unwrap().unwrap();
                assert!(step.written_bytes <= budget.min(chunk.len()));
                assert_eq!(step.progress.copied_bytes, step.written_bytes);
                assert!(chunk[step.written_bytes..].iter().all(|byte| *byte == 0x55));
                output.extend_from_slice(&chunk[..step.written_bytes]);
                if step.row_complete { rows.push(output.len()); }
                if step.done { break; }
            }
            assert_eq!(output, serde_json::from_value::<Vec<u8>>(fixture["planes"][channel].clone()).unwrap());
            assert_eq!(rows, vec![2, 4]);
            let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
            assert!(turn.with_effect(|effect| work.close(&wrong, effect)).unwrap().unwrap().0.result.is_err());
            let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
            assert!(turn.with_effect(|effect| work.close(&snapshot, effect)).unwrap().unwrap().0.result.unwrap().is_some());
            assert!(work.terminal_is_empty());
        }
    }
    let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
    assert!(turn.with_effect(|effect| PsdRawPlaneWork::admit(&snapshot, 0, 3, effect)).unwrap().unwrap().0.result.is_err());
    let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
    let (mut cancelled, _) = turn.with_effect(|effect| PsdRawPlaneWork::admit(&snapshot, 0, 4, effect)).unwrap().unwrap().0.result.unwrap().unwrap();
    cancelled.cancel();
    let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
    assert!(turn.with_effect(|effect| cancelled.advance(&snapshot, &mut [0; 1], 1, effect)).unwrap().unwrap().0.result.is_err());
    let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
    assert!(turn.with_effect(|effect| cancelled.close(&snapshot, effect)).unwrap().unwrap().0.result.unwrap().is_some());
    let original = match Arc::try_unwrap(snapshot) { Ok(snapshot) => snapshot, Err(_) => panic!("plane owner must release its snapshot") };
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(original);
    let wrong = match Arc::try_unwrap(wrong) { Ok(snapshot) => snapshot, Err(_) => panic!("wrong witness is not retained") };
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(wrong);
}

#[test]
fn raw_plane_work_streams_nested_layer_and_mask_samples() {
    let source = include_bytes!("../../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd");
    let (decoded, _) = semio_s_artifact_stdio_psd::decode_psd(source, Default::default(), &mut |_| true).unwrap();
    let snapshot = Arc::new(super::super::super::raster_snapshot_from_decoded_psd(&decoded, &mut || Ok(())).unwrap().snapshot);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("raw-plane-work.json")).unwrap();
    let path: Vec<u8> = serde_json::from_value(fixture["nested"]["path"].clone()).unwrap();
    for (channel, expected) in fixture["nested"]["planes"].as_object().unwrap() {
        let expected: Vec<u8> = serde_json::from_value(expected.clone()).unwrap();
        let channel = channel.parse::<i16>().unwrap();
        let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
        let (mut work, _) = turn.with_effect(|effect| PsdRawPlaneWork::admit_layer(&snapshot, &path, channel, expected.len(), effect))
            .unwrap().unwrap().0.result.unwrap().unwrap();
        for (index, expected) in expected.iter().enumerate() {
            let mut output = [0x55; 2];
            let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
            let step = turn.with_effect(|effect| work.advance(&snapshot, &mut output, 1, effect)).unwrap().unwrap().0.result.unwrap().unwrap();
            assert_eq!(output, [*expected, 0x55]);
            assert_eq!(step.written_bytes, 1);
            assert_eq!(step.done, index == 1);
        }
        let mut turn = OriginalRetirementPump::new().turn(4096, u64::MAX, default_now_us, grant()).unwrap();
        assert!(turn.with_effect(|effect| work.close(&snapshot, effect)).unwrap().unwrap().0.result.unwrap().is_some());
    }
    let snapshot = Arc::try_unwrap(snapshot).unwrap_or_else(|_| panic!("all plane aliases returned"));
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
}
