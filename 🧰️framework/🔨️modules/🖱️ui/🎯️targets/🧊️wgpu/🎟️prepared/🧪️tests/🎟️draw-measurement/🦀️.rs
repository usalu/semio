use crate::*;
use semio_framework_job::{root_cancel_token, Generation, OperationId, StepBudget};
use semio_ui_theme::Rgba;

#[test]
fn draw_measurement_batches_only_paid_units_in_the_current_section() {
    let _guard = testing::prepared_process_guard();
    let cases: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let grant = ui_contract::UI_WORKER_RETIREMENT_POLICY;
    for row in cases.as_array().unwrap() {
        let mut draw = DrawList::default();
        for index in 0..row["instances"].as_u64().unwrap() {
            draw.push_solid([index as f32, 0.0, 1.0, 1.0], Rgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 });
        }
        let mut job = PreparedRenderJob::new(PreparedRenderInput::new(1, 3, draw, None, 0.0), 1);
        let mut preview = 0;
        let mut step = |job: &mut PreparedRenderJob, fuel| {
            let (outcome, receipt) = testing::observe_prepared_step(job, OperationId(1), Generation(3), StepBudget::new(fuel, 10, grant), root_cancel_token(), testing::now_ms, &mut preview, grant);
            assert!(receipt.fits(testing::close_source::STOCK));
            outcome
        };
        for _ in 0..128 {
            if matches!(job.section, PreparationSection::Draw) {
                break;
            }
            assert!(matches!(step(&mut job, 100), None | Some(JobOutcomeKind::Yield)));
        }
        assert!(matches!(job.section, PreparationSection::Draw));
        assert_eq!(job.usage.draw_items, 0);
        assert_eq!(step(&mut job, row["fuel"].as_u64().unwrap()), Some(JobOutcomeKind::Yield));
        assert_eq!(job.usage.draw_items, row["measuredItems"].as_u64().unwrap() as usize, "{}", row["name"]);
        assert_eq!(matches!(job.section, PreparationSection::Overlay), row["section"] == "Overlay");
        drop(job);
        testing::drain_abandoned_preparations();
    }
}
