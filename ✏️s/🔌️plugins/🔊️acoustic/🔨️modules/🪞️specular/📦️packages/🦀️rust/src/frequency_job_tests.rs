//! 🧪️ Mounted-grant frequency job publication and cancellation laws.

use super::*;
use semio_acoustic_room::room_codec::AcousticSnapshot;
use semio_acoustic_simulation::{default_scene, impulse::ImpulseOptions, room_frequency::RoomFrequencyCursor};
use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_tool_run::ToolRunId;

const TURN: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 128,
    maximum_copy_bytes: 32768,
    maximum_capacity_bytes: 32768,
    maximum_release_bytes: 65536,
    maximum_depth: 128,
};
const STOCK: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 1 << 22,
    maximum_copy_bytes: 1 << 28,
    maximum_capacity_bytes: 1 << 26,
    maximum_release_bytes: 1 << 28,
    maximum_depth: 128,
};

enum Outcome {
    Pending,
    Preview(Vec<u8>),
    Complete,
    Cancelled,
}

fn fixture() -> (OriginalJobFixtureCaller, OriginalJobDecodeOwner, FrequencyJob) {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(731), Generation(1), STOCK, || Some(1), u64::MAX, 1 << 30);
    let decoder = caller.receipted_decoder(TURN);
    let seed = FrequencySeed::from_snapshot(&AcousticSnapshot::default(), "", "", 0, 0).unwrap();
    let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 7, run: 13 }, [0; 32]);
    (caller, decoder, FrequencyJob::new(identity, seed))
}

fn turn(caller: &mut OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner, job: &mut FrequencyJob, grant: RetainedCloneGrant) -> Outcome {
    caller.refreshed_turn_with_decoder(grant, decoder, |cx| {
        Ok(match job.step_value(cx)? {
            None => Outcome::Pending,
            Some(JobOutcomeBorrow::PreviewReady { payload, .. }) => {
                let mut bytes = Vec::new();
                for ordinal in 0..payload.page_count() {
                    bytes.extend_from_slice(payload.page(ordinal).expect("retained preview page"));
                }
                Outcome::Preview(bytes)
            }
            Some(JobOutcomeBorrow::Complete { .. }) => Outcome::Complete,
            Some(JobOutcomeBorrow::Cancelled { .. }) => Outcome::Cancelled,
            _ => panic!("unexpected frequency outcome"),
        })
    }).unwrap()
}

fn close(caller: &mut OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner, job: &mut FrequencyJob) {
    job.begin_close();
    let denied = RetainedCloneGrant { maximum_items: 0, ..TURN };
    let step = caller.retirement_turn_with_decoder(denied, decoder, |cx| job.close_step(cx)).unwrap();
    assert!(matches!(step, InteractiveJobCloseStep::Pending { .. }));
    for _ in 0..10000 {
        if job.terminal_is_empty() { break; }
        caller.retirement_turn_with_decoder(TURN, decoder, |cx| job.close_step(cx)).unwrap();
    }
    assert!(job.terminal_is_empty());
}

#[test]
fn original_run_yields_at_small_birth_grant_then_publishes_exact_response() {
    let (mut caller, mut decoder, mut job) = fixture();
    let underfunded = RetainedCloneGrant { maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, ..TURN };
    assert!(matches!(turn(&mut caller, &mut decoder, &mut job, underfunded), Outcome::Pending));
    assert!(job.work.cursor().is_none());
    assert_eq!(caller.business_receipt(), RetainedCloneProgress::default());

    let options = ImpulseOptions::default();
    let mut reference = RoomFrequencyCursor::new(&default_scene(), "source-1", "receiver-1", &options).unwrap().with_correlation();
    while !reference.advance(1024).unwrap() {}
    let expected = frequency_result::encode_listening(0, 0, reference.result().unwrap(), reference.correlation_result().unwrap()).unwrap();
    let (source, receiver, _, correlation) = frequency_result::decode_listening(&expected).unwrap();
    assert_eq!((source, receiver, correlation.bands.len()), (0, 0, 7));
    let mut previews = 0;
    let mut matched = false;
    let mut complete = false;
    for _ in 0..24000 {
        match turn(&mut caller, &mut decoder, &mut job, TURN) {
            Outcome::Preview(bytes) => {
                previews += 1;
                matched |= bytes.windows(expected.len()).any(|window| window == expected);
            }
            Outcome::Complete => { complete = true; break; }
            Outcome::Cancelled => panic!("uncancelled run"),
            Outcome::Pending => {}
        }
    }
    assert!(previews > 2);
    assert!(matched && complete);
    close(&mut caller, &mut decoder, &mut job);
    caller.close_decoder(&mut decoder, TURN);
    caller.retire(STOCK);
}

#[test]
fn original_run_cancels_and_retires_partial_impulse_storage() {
    let (mut caller, mut decoder, mut job) = fixture();
    for _ in 0..10000 {
        if job.work.cursor().is_some_and(|cursor| matches!(cursor.progress(), RoomFrequencyProgress::Impulse { frames, .. } if frames > 0)) { break; }
        assert!(!matches!(turn(&mut caller, &mut decoder, &mut job, TURN), Outcome::Complete | Outcome::Cancelled));
    }
    let progress = job.work.cursor().expect("settled impulse").progress();
    assert!(matches!(progress, RoomFrequencyProgress::Impulse { frames, total } if frames > 0 && frames < total));
    caller.cancel().cancel_now();
    assert!(matches!(turn(&mut caller, &mut decoder, &mut job, TURN), Outcome::Cancelled));
    close(&mut caller, &mut decoder, &mut job);
    caller.close_decoder(&mut decoder, TURN);
    caller.retire(STOCK);
}
