use super::*;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetainedWorkPoll};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl, NativeDecodeProgress};
use semio_framework_value_testing_admission as admission;
use std::cell::Cell;

fn corpus() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🎟️normal/member-index.json")).unwrap()
}

fn observe_members(source: &str, max_turns: u64) -> (Value, usize, usize) {
    use semio_framework_value::retained_clone::AuthoringWallet;
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26,
        maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 256 };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536,
        maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: stock.maximum_depth };
    let mut budget = AuthoringWallet::new(stock, 1 << 28);
    let mut accept = |_| true;
    let mut control = NativeDecodeControl::new(stock.maximum_capacity_bytes, &mut accept);
    let mut cursor = JsonParseCursor::new(JsonMemberPolicy::Reject);
    let mut allocated = 0;
    let mut short_turns = 0;
    for _ in 0..max_turns {
        let members = cursor.frames.last().filter(|frame| frame.state == KEY_SEARCH);
        let checked = members.is_some();
        if members.and_then(|frame| frame.key.as_deref()) == Some("a") { short_turns += 1; }
        let result = budget.run(grant, 128, |effect| cursor.step(source, 1, &mut control, effect)).unwrap().unwrap().output.unwrap();
        let receipt = cursor.normal_step_progress();
        budget.post(receipt).unwrap();
        if checked { allocated += receipt.retained_capacity_bytes; }
        if let Some(result) = result { return (result, allocated, short_turns); }
    }
    panic!("JSON member source exceeded its fixture work budget");
}

#[test]
fn json_member_index_defers_ordered_backing_and_bounds_a_short_probe() {
    use std::fmt::Write as _;
    let fixture = corpus();
    let ordered = &fixture["ordered"];
    let mut source = String::new();
    for row in 0..ordered["rows"].as_u64().unwrap() {
        write!(&mut source, "{}\"item{row:03}\":{row}", if row == 0 { "{" } else { "," }).unwrap();
    }
    source.push('}');
    let (value, allocated, _) = observe_members(&source, ordered["maximumTurns"].as_u64().unwrap());
    assert_eq!(allocated, 0);
    assert_eq!(crate::to_string(&value), source);
    let skew = &fixture["shortProbe"];
    let mut source = String::from("{\"z\":0");
    for row in 1..=skew["longRows"].as_u64().unwrap() as usize {
        write!(&mut source, ",\"{}x\":{row}", "a".repeat(row)).unwrap();
    }
    source.push_str(",\"a\":-1}");
    let (value, allocated, short_turns) = observe_members(&source, skew["maximumTurns"].as_u64().unwrap());
    assert!(allocated > 0);
    assert!((1..=skew["maximumLookupTurns"].as_u64().unwrap() as usize).contains(&short_turns), "{short_turns}");
    assert_eq!(crate::to_string(&value), source);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&crate::to_string(&value)).unwrap(),
        serde_json::from_str::<serde_json::Value>(&source).unwrap());
}

fn turn<R>(bank: &mut admission::EffectBank, grant: RetainedCloneGrant, work: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
    let (mut work, mut output) = (Some(work), None);
    let (RetainedWorkPoll::Complete(turn), _) = admission::driven::<ValueError>(bank, grant, 1 << 20, |effect, reply, _| {
        output = Some(work.take().unwrap()(effect));
        Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))
    }) else { panic!("native JSON member test effect did not settle"); };
    turn.result.unwrap();
    bank.take_admitted();
    output.unwrap()
}

#[test]
fn json_member_index_abandons_reserved_and_published_branches() {
    let corpus = corpus();
    let fixture = &corpus["abandon"];
    let source = fixture["source"].as_str().unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(source).unwrap()["ab"], 3);
    let maximum_turns = fixture["maximumTurns"].as_u64().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536,
        maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 256 };
    let mut bank = admission::EffectBank::new(admission::BankWallet::from_profile(&serde_json::json!({
        "items": 1u64 << 30, "copyBytes": 1u64 << 40, "capacityBytes": 1u64 << 40,
        "releaseBytes": 1u64 << 40, "depth": 1u64 << 20, "fuel": 1u64 << 60,
    })));
    for phase in fixture["phases"].as_array().unwrap() {
        let mut cursor = JsonGrammarCursor::<DslValue>::new(JsonMemberPolicy::Reject);
        let armed = Cell::new(false);
        let mut accepts = |event: NativeDecodeProgress| !(armed.get() && event.total == 1 && event.completed == 0);
        let mut control = NativeDecodeControl::new(1 << 20, &mut accepts);
        let mut allocated = 0;
        for _ in 0..maximum_turns {
            if cursor.frames.last().is_some_and(|frame| frame.state == KEY_SEARCH && frame.entries.len() == 1)
                && cursor.normal_step_demands(source).unwrap().capacity_bytes > 0 { break; }
            assert!(turn(&mut bank, grant, |effect| cursor.step(source, 1, &mut control, effect)).unwrap().is_none());
            allocated += cursor.normal_step_progress().retained_capacity_bytes;
        }
        assert!(cursor.frames.last().is_some_and(|frame| frame.state == KEY_SEARCH && frame.entries.len() == 1));
        let demand = cursor.normal_step_demands(source).unwrap();
        assert!(demand.capacity_bytes > 0);
        let denied = RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..grant };
        let position = cursor.position();
        let owned = control.owned_bytes();
        assert!(turn(&mut bank, denied, |effect| cursor.step(source, 1, &mut control, effect)).unwrap().is_none());
        assert_eq!(cursor.position(), position);
        assert_eq!(cursor.normal_step_progress(), Default::default());
        assert_eq!(control.owned_bytes(), owned);
        let (result, physical) = turn(&mut bank, grant, |effect| {
            let result = cursor.step(source, 1, &mut control, effect);
            (result, *effect.actual())
        });
        assert!(result.unwrap().is_none());
        let born = cursor.normal_step_progress().retained_capacity_bytes;
        assert_eq!(physical, Some(born));
        assert!(born > 0);
        allocated += born;
        if phase == "published" {
            for _ in 0..maximum_turns {
                if cursor.frames.last().is_some_and(|frame| frame.state == 3) { break; }
                assert!(turn(&mut bank, grant, |effect| cursor.step(source, 1, &mut control, effect)).unwrap().is_none());
                allocated += cursor.normal_step_progress().retained_capacity_bytes;
            }
            assert!(cursor.frames.last().is_some_and(|frame| frame.state == 3 && frame.entries.len() == 1));
        }
        control.begin_stage(1).unwrap();
        armed.set(true);
        assert!(matches!(turn(&mut bank, grant, |effect| cursor.step(source, 1, &mut control, effect)),
            Err(JsonError::Native(error)) if error.kind == ValueRefusalKind::Canceled));
        assert_eq!(cursor.position(), position);
        assert_eq!(cursor.normal_step_progress(), Default::default());
        let cursor = JsonSourceCursor::from_grammar(source, cursor);
        let (owner, birth) = turn(&mut bank, grant, |effect| cursor.into_retirement(effect)).result.map_err(|(error, _)| error).unwrap();
        allocated += birth.retained_capacity_bytes;
        let mut owner = Some(owner);
        let mut released = 0;
        for _ in 0..maximum_turns {
            if owner.is_none() { break; }
            let RetainedWorkPoll::Complete(close) = turn(&mut bank, grant, |effect| semio_framework_value::close_factory_ticket(&mut owner, grant.maximum_copy_bytes, effect))
                else { panic!("native JSON member retirement did not settle its chosen effect"); };
            let close = close.result.unwrap();
            let receipt = close.progress();
            assert!(receipt.fits(grant));
            allocated += receipt.retained_capacity_bytes;
            released += receipt.released_bytes;
        }
        assert!(owner.is_none());
        assert_eq!(released, allocated);
    }
}
