//! 🧪️ Retained coverage publication and cancellation laws.

use super::*;
use semio_acoustic_simulation::{CoverageGrid, default_scene};
use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_tool_run::ToolRunId;

const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 128, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 65536, maximum_depth: 128 };
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 22, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 28, maximum_depth: 128 };

enum Outcome { Pending, Preview(Vec<u8>), Complete, Cancelled }

fn fixture() -> (OriginalJobFixtureCaller, OriginalJobDecodeOwner, CoverageJob, Vec<Vec<u8>>) {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(731), Generation(1), STOCK, || Some(1), u64::MAX, 1 << 30);
    let decoder = caller.receipted_decoder(TURN);
    let scene = default_scene();
    let grid = CoverageGrid { rows: 2, columns: 3, height: 1.5 };
    let plan = CoveragePlan::new(&scene.room, &scene.sources[0], grid).unwrap();
    let expected = (0..grid.rows).map(|row| plan.record_row(row as u8, 0).unwrap().to_vec()).collect();
    let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 7, run: 13 }, [0; 32]);
    (caller, decoder, CoverageJob::new(identity, plan, 0), expected)
}

fn turn(caller: &mut OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner, job: &mut CoverageJob) -> Outcome {
    caller.refreshed_turn_with_decoder(TURN, decoder, |cx| {
        Ok(match job.step_value(cx)? {
            None => Outcome::Pending,
            Some(JobOutcomeBorrow::PreviewReady { payload, .. }) => {
                let mut bytes = Vec::new();
                for ordinal in 0..payload.page_count() { bytes.extend_from_slice(payload.page(ordinal).unwrap()); }
                Outcome::Preview(bytes)
            }
            Some(JobOutcomeBorrow::Complete { .. }) => Outcome::Complete,
            Some(JobOutcomeBorrow::Cancelled { .. }) => Outcome::Cancelled,
            _ => panic!("unexpected coverage outcome"),
        })
    }).unwrap()
}

fn close(caller: &mut OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner, job: &mut CoverageJob) {
    job.begin_close();
    for _ in 0..10000 {
        if job.terminal_is_empty() { break; }
        caller.retirement_turn_with_decoder(TURN, decoder, |cx| job.close_step(cx)).unwrap();
    }
    assert!(job.terminal_is_empty());
}

#[test]
fn rows_are_published_in_order_before_completion() {
    let (mut caller, mut decoder, mut job, expected) = fixture();
    let mut previews = Vec::new();
    let mut complete = false;
    for _ in 0..10000 {
        match turn(&mut caller, &mut decoder, &mut job) {
            Outcome::Preview(bytes) => previews.push(bytes),
            Outcome::Complete => { complete = true; break; }
            Outcome::Cancelled => panic!("uncancelled job"),
            Outcome::Pending => {}
        }
    }
    assert!(complete);
    assert_eq!(previews.len(), expected.len());
    for (preview, row) in previews.iter().zip(&expected) { assert!(preview.windows(row.len()).any(|window| window == row)); }
    close(&mut caller, &mut decoder, &mut job);
    caller.close_decoder(&mut decoder, TURN);
    caller.retire(STOCK);
}

#[test]
fn cancellation_retires_a_partial_row() {
    let (mut caller, mut decoder, mut job, _) = fixture();
    assert!(matches!(turn(&mut caller, &mut decoder, &mut job), Outcome::Pending));
    assert!(job.building.is_some());
    caller.cancel().cancel_now();
    assert!(matches!(turn(&mut caller, &mut decoder, &mut job), Outcome::Cancelled));
    close(&mut caller, &mut decoder, &mut job);
    caller.close_decoder(&mut decoder, TURN);
    caller.retire(STOCK);
}
