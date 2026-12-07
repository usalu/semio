use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, default_now_us};
use semio_framework_value::{RetainedCloneGrant, retained_clone::RetainedCloneSource};

const GRANT: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 4096,
    maximum_copy_bytes: 4096,
    maximum_capacity_bytes: 1024 * 1024,
    maximum_release_bytes: 1024 * 1024,
    maximum_depth: 64,
};
const STOCK: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: usize::MAX / 4,
    maximum_copy_bytes: usize::MAX / 4,
    maximum_capacity_bytes: usize::MAX / 4,
    maximum_release_bytes: usize::MAX / 4,
    maximum_depth: 128,
};

#[test]
fn one_borrowed_row_emits_exact_bytes_and_cancels_without_losing_its_source() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("borrowed-row.fixture.json")).unwrap();
    let rows: Vec<String> = serde_json::from_value(fixture["rows"].clone()).unwrap();
    let index = fixture["index"].as_u64().unwrap() as usize;
    let size = fixture["copyPage"].as_u64().unwrap() as usize;
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(168), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
    let mut admission = RetainedCloneSource::<Vec<String>>::admission_owned(rows, ());
    let mut source = None;
    for _ in 0..64 {
        if admission.terminal_is_empty() { break; }
        caller.turn(GRANT, |cx| {
            let grant = cx.retained_grant();
            if let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| match admission.phase() {
                "projectionStart" => admission.project_owned(effect),
                "ready" => admission.take_output(&mut source, effect),
                _ => admission.advance(effect),
            })? {
                receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?;
            }
            Ok(())
        }).unwrap();
    }
    assert!(admission.terminal_is_empty());
    let mut source = source.expect("original fixture source admitted");
    let location = source.try_borrow().unwrap().get()[index].as_ptr();
    for cancel in [false, true] {
        let mut row = BorrowedRowEncoder::default();
        for _ in 0..64 {
            let reference = source.try_borrow().unwrap().project(index, |rows| &rows[index] as &dyn ArtifactCanonicalJsonTree);
            if caller.turn(GRANT, |cx| row.bind(reference, cx)).unwrap() { break; }
        }
        assert!(!row.is_empty());
        let mut wire = Vec::new();
        let mut scratch = vec![0; size];
        for _ in 0..4096 {
            let state = caller.turn(GRANT, |cx| row.advance(&mut scratch, cx)).unwrap();
            wire.extend_from_slice(&scratch[..state.written]);
            if state.done || cancel && !wire.is_empty() { break; }
        }
        if cancel {
            assert!(!row.is_empty());
            assert!(!wire.is_empty());
            caller.cancel().cancel_now();
            for _ in 0..4096 {
                if caller.retirement_turn(GRANT, |cx| row.close(cx)).unwrap() { break; }
            }
        } else {
            assert_eq!(wire, fixture["expected"].as_str().unwrap().as_bytes());
        }
        assert!(row.is_empty());
        assert_eq!(source.try_borrow().unwrap().get()[index].as_ptr(), location);
    }
    for _ in 0..4096 {
        if source.terminal_is_empty() { break; }
        caller.retirement_turn(GRANT, |cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            close_original_effect_step(cx, source.next_close_demand(body)?, |effect| source.close_step(body, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(source.terminal_is_empty());
    caller.retire(STOCK);
}
