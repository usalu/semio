//! 🔁️ Each owner retires one escrow row, so owners succeeding one another on one Source never fill the fixed table with unacknowledged tombstones.
use super::{account,caller,checkpoint,measured,quantum,stock};

#[test]
fn successive_owners_on_one_source_never_exhaust_the_escrow_table() {
    let mut caller = caller();
    for owner in 0..128 {
        let mut decoder = caller.admitted_decoder();
        checkpoint(&mut caller, &mut decoder);
        for _ in 0..4096 {
            if decoder.terminal_is_empty() {
                break;
            }
            caller.bare_turn(quantum(), |cx| cx.with_original_retirement(|cx| { decoder.close_on_source(cx)?; Ok(()) })).unwrap_or_else(|error| panic!("owner {owner}: {error:?}"));
        }
        assert!(decoder.terminal_is_empty(), "owner {owner} never retired");
    }
    caller.retire(quantum());
}

#[test]
fn resident_scope_service_reclaims_acknowledged_rows_across_successive_turns() {
    let mut caller = caller();
    caller.birth_returns(stock());
    let mut decoder = caller.admitted_decoder();
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/scope-reclaim.json")).unwrap();
    let successes = law["successes"].as_u64().unwrap() as usize;
    let maximum_turns = law["maximumTurns"].as_u64().unwrap() as usize;
    let mut completed = 0;
    let mut identity = None;
    for turn in 0..maximum_turns {
        if completed == successes { break; }
        measured(&mut caller, &mut decoder, |cx| {
            if !cx.original_receiving_scope_held() { return Ok(()); }
            let mut out = None;
            let opened = account(cx, |cx| cx.with_native_receiving(&mut out, |native, _| native.checkpoint()))?;
            assert!(opened, "resident scope did not serve turn {turn}");
            let current = cx.native_receiving_identity().expect("the original decoder retains its receipt");
            if let Some(original) = identity { assert_eq!(current, original); } else { identity = Some(current); }
            account(cx, |_| drop(out));
            cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(), Default::default())?;
            completed += 1;
            Ok(())
        });
    }
    assert_eq!(completed, successes, "resident scope service must recycle its acknowledged rows");
    super::close(caller, decoder);
}
