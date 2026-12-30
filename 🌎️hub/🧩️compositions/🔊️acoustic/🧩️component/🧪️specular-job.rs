//! 🧪️ Funded producer outcomes and cancellation on the original caller.

use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_tool_run::ToolRunId;

const TURN: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 128, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096,
    maximum_release_bytes: 65536, maximum_depth: 128,
};
const STOCK: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 1 << 22, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 26,
    maximum_release_bytes: 1 << 28, maximum_depth: 128,
};

enum Outcome { Pending, Preview([u8;8192], usize), Complete, Cancelled }

fn fixture() -> (OriginalJobFixtureCaller, semio_framework_job::OriginalJobDecodeOwner, SpecularJob) {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(731), Generation(1), STOCK, || Some(1), u64::MAX, 1 << 30);
    let decoder = caller.receipted_decoder(TURN);
    let snapshot = super::super::super::room_codec::AcousticSnapshot::default();
    let seed = super::super::specular_custody::SpecularSeed::from_snapshot(&snapshot, &super::super::specular_config::SpecularSelection::default()).unwrap();
    let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 7, run: 13 }, [0;32]);
    (caller, decoder, SpecularJob::new(identity, seed))
}

fn turn(caller: &mut OriginalJobFixtureCaller, decoder: &mut semio_framework_job::OriginalJobDecodeOwner, job: &mut SpecularJob, grant: RetainedCloneGrant) -> Outcome {
    caller.refreshed_turn_with_decoder(grant, decoder, |cx| {
        Ok(match job.step_value(cx)? {
            None => Outcome::Pending,
            Some(JobOutcomeBorrow::PreviewReady { payload, .. }) => {
                let mut bytes = [0;8192];
                let mut used = 0;
                for i in 0..payload.page_count() {
                    let page = payload.page(i).expect("retained preview page");
                    assert!(used + page.len() <= bytes.len());
                    bytes[used..used + page.len()].copy_from_slice(page);
                    used += page.len();
                }
                Outcome::Preview(bytes, used)
            }
            Some(JobOutcomeBorrow::Complete { .. }) => Outcome::Complete,
            Some(JobOutcomeBorrow::Cancelled { .. }) => Outcome::Cancelled,
            _ => panic!("unexpected acoustic job outcome"),
        })
    }).expect("funded producer turn")
}

fn close(caller: &mut OriginalJobFixtureCaller, decoder: &mut semio_framework_job::OriginalJobDecodeOwner, job: &mut SpecularJob) {
    job.begin_close();
    let denied = RetainedCloneGrant { maximum_items: 0, ..TURN };
    let denied_step = caller.retirement_turn_with_decoder(denied, decoder, |cx| job.close_step(cx)).expect("denied retirement");
    assert!(matches!(denied_step, InteractiveJobCloseStep::Pending { .. }));
    assert!(!job.terminal_is_empty());
    for _ in 0..10000 {
        if job.terminal_is_empty() { break; }
        let step = caller.retirement_turn_with_decoder(TURN, decoder, |cx| job.close_step(cx)).expect("funded producer retirement");
        if matches!(step, InteractiveJobCloseStep::Complete { .. }) { assert!(job.terminal_is_empty()); }
    }
    assert!(job.terminal_is_empty(), "producer must physically retire all owners");
}

#[test]
fn original_producer_emits_progress_then_exact_final_result_and_retires() {
    let (mut caller, mut decoder, mut job) = fixture();
    let denied = RetainedCloneGrant { maximum_items: 0, ..TURN };
    assert!(matches!(turn(&mut caller, &mut decoder, &mut job, denied), Outcome::Pending));
    assert_eq!(job.completed, 0);
    assert_eq!(caller.business_receipt(), RetainedCloneProgress::default());
    let scene = semio_acoustic_simulation::default_scene();
    let expected = super::super::specular_result::encode(&semio_acoustic_simulation::specular::analyze(&scene, "source-1", "receiver-1", super::super::specular_table::MAX_ORDER).unwrap()).unwrap();
    let mut previews = 0;
    let mut matched = false;
    let mut complete = false;
    for _ in 0..10000 {
        match turn(&mut caller, &mut decoder, &mut job, TURN) {
            Outcome::Preview(bytes, len) => {
                previews += 1;
                matched |= bytes[..len].windows(expected.len()).any(|window| window == expected);
            }
            Outcome::Complete => { complete = true; break; }
            Outcome::Cancelled => panic!("uncancelled producer"),
            Outcome::Pending => {}
        }
    }
    assert!(previews > 1, "long analysis must publish intermediate progress");
    assert!(matched, "final tick must include the exact fixed result payload");
    assert!(complete);
    close(&mut caller, &mut decoder, &mut job);
    caller.close_decoder(&mut decoder, TURN);
    caller.retire(STOCK);
}

#[test]
fn original_producer_cancellation_retires_partial_work() {
    let (mut caller, mut decoder, mut job) = fixture();
    for _ in 0..10000 {
        if job.completed > 0 { break; }
        assert!(matches!(turn(&mut caller, &mut decoder, &mut job, TURN), Outcome::Pending));
    }
    assert!(job.completed > 0);
    caller.cancel().cancel_now();
    assert!(matches!(turn(&mut caller, &mut decoder, &mut job, TURN), Outcome::Cancelled));
    close(&mut caller, &mut decoder, &mut job);
    caller.close_decoder(&mut decoder, TURN);
    caller.retire(STOCK);
}
