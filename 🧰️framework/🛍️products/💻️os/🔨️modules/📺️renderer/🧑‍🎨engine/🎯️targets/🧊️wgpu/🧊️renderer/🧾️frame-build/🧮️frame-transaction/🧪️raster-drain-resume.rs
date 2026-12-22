//! 🧪️ Raster drain resumes the exact interrupted transaction phase.
use super::{AppFrameTransactionPhase, FrameTransactionStage, RasterDrainResume};

#[test]
fn drain_resumes_the_original_phase_and_optional_stage() {
    let rows: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🧪️raster-drain-resume.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let resume = match row["resume"].as_str().unwrap() {
            "build" => RasterDrainResume::Build,
            "finish" => RasterDrainResume::Finish,
            _ => panic!("unknown raster drain resume"),
        };
        let (phase, stage) = resume.after_drain();
        let expected_phase = match row["phase"].as_str().unwrap() {
            "build" => AppFrameTransactionPhase::Build,
            "finish" => AppFrameTransactionPhase::Finish,
            _ => panic!("unknown raster drain phase"),
        };
        let expected_stage = match row["stage"].as_str() {
            None => None,
            Some("build-render-packets") => Some(FrameTransactionStage::BuildRenderPackets),
            _ => panic!("unknown raster drain stage"),
        };
        assert_eq!(phase, expected_phase);
        assert_eq!(stage, expected_stage);
    }
}
