//! 🗂️ A retained dictionary receives arbitrary source order and closes under its original grants.
use semio_framework_dsl_record_receiving_owned::{DslOwnedReceivingField, OwnedFieldReceiving};
use semio_framework_dsl_record_ownership::FieldValue;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll, retained_clone::ordered_map::RetainedOrderedMap};

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 } }

#[test]
fn unordered_map_matches_serde_and_closes() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️law.json")).unwrap();
    let entries = law["entries"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().to_owned(), row[1].as_i64().unwrap())).collect::<Vec<_>>();
    let expected = entries.iter().cloned().collect::<std::collections::BTreeMap<_,_>>();
    let mut input = Some(FieldValue::Map(entries.into_iter().map(|(key,value)| (key, FieldValue::Int(value))).collect()));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1012), Generation(1), grant(), || Some(1), u64::MAX, 1 << 30);
    let mut cursor = <RetainedOrderedMap<String,i64>>::receiving_cursor();
    let mut output = None;
    for _ in 0..law["maxTurns"].as_u64().unwrap() {
        if output.is_some() { break; }
        caller.turn(grant(), |cx| {
            let (poll, _) = cx.with_original_effect(grant(), |_, effect| if cursor.is_ready() { cursor.take_into(&mut output, effect).map_err(Into::into) } else { cursor.advance_local(&mut input, 32768, effect) })?.expect("funded map turn");
            if let RetainedWorkPoll::Complete(turn) = poll { cx.consume_retained(turn.result.expect("map receives"))?; cx.consume_fuel(u64::try_from(turn.work).unwrap()); }
            Ok(())
        }).unwrap();
    }
    let result = output.take().expect("map finishes");
    let actual = result.iter().map(|(key,value)| (key.clone(), *value)).collect::<std::collections::BTreeMap<_,_>>();
    assert_eq!(serde_json::to_value(actual).unwrap(), serde_json::to_value(expected).unwrap());
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(result);
    for _ in 0..law["maxTurns"].as_u64().unwrap() {
        if retirement.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| { let demand = retirement.selected_demand(grant().maximum_copy_bytes)?; semio_framework_job::close_original_retained_step(cx, demand, |loan| { let result = retirement.step(loan); semio_framework_value::RetainedWorkOutcome { result, work: retirement.last_turn_work() } })?; Ok(()) }).unwrap();
    }
    assert!(retirement.terminal_is_empty());
    for _ in 0..law["maxTurns"].as_u64().unwrap() {
        if cursor.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| { let (poll, _) = cx.with_original_effect(grant(), |_, effect| cursor.close_step(effect))?.expect("funded map close"); if let RetainedWorkPoll::Complete(turn) = poll { cx.consume_retained(turn.result.expect("map closes"))?; cx.consume_fuel(u64::try_from(turn.work).unwrap()); } Ok(()) }).unwrap();
    }
    assert!(cursor.terminal_is_empty()); caller.retire(grant());
}

#[test]
fn denied_and_cancelled_map_keep_original_owners_until_close() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️law.json")).unwrap();
    let mut input = Some(FieldValue::Map(law["entries"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().to_owned(), FieldValue::Int(row[1].as_i64().unwrap()))).collect()));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1013), Generation(1), grant(), || Some(1), u64::MAX, 1 << 30);
    let mut cursor = <RetainedOrderedMap<String,i64>>::receiving_cursor();
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant() };
    caller.turn(grant(), |cx| { let (poll, _) = cx.with_original_effect(denied, |_, effect| cursor.advance_local(&mut input, 4096, effect))?.expect("denied turn"); if let RetainedWorkPoll::Complete(turn) = poll { assert_eq!(turn.result.unwrap(), Default::default()); } Ok(()) }).unwrap();
    assert!(input.is_some());
    caller.turn(grant(), |cx| { let (poll, _) = cx.with_original_effect(grant(), |_, effect| cursor.advance_local(&mut input, 4096, effect))?.expect("admitted turn"); if let RetainedWorkPoll::Complete(turn) = poll { cx.consume_retained(turn.result.unwrap())?; cx.consume_fuel(u64::try_from(turn.work).unwrap()); } Ok(()) }).unwrap();
    assert!(input.is_none());
    for _ in 0..law["maxTurns"].as_u64().unwrap() {
        if cursor.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| { let (poll, _) = cx.with_original_effect(grant(), |_, effect| cursor.close_step(effect))?.expect("funded cancellation close"); if let RetainedWorkPoll::Complete(turn) = poll { cx.consume_retained(turn.result.expect("cancel closes"))?; cx.consume_fuel(u64::try_from(turn.work).unwrap()); } Ok(()) }).unwrap();
    }
    assert!(cursor.terminal_is_empty()); caller.retire(grant());
}

#[test]
fn duplicate_keys_refuse_and_retire_the_original_rows() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️law.json")).unwrap();
    let mut input = Some(FieldValue::Map(law["duplicate"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().to_owned(), FieldValue::Int(row[1].as_i64().unwrap()))).collect()));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1014), Generation(1), grant(), || Some(1), u64::MAX, 1 << 30);
    let mut cursor = <RetainedOrderedMap<String,i64>>::receiving_cursor();
    let mut failure = None;
    for _ in 0..law["maxTurns"].as_u64().unwrap() {
        if failure.is_some() { break; }
        caller.turn(grant(), |cx| {
            let (poll, _) = cx.with_original_effect(grant(), |_, effect| cursor.advance_local(&mut input, 4096, effect))?.expect("funded map turn");
            if let RetainedWorkPoll::Complete(turn) = poll {
                let progress = match &turn.result { Ok(progress) => *progress, Err(error) => error.retained_progress() };
                cx.consume_retained(progress)?; cx.consume_fuel(u64::try_from(turn.work).unwrap());
                if let Err(error) = turn.result { failure = Some(error); }
            }
            Ok(())
        }).unwrap();
    }
    let error = failure.expect("duplicate must be refused");
    assert_eq!(error.refusal_kind(), Some(semio_framework_value::ValueRefusalKind::InvalidValue));
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(error);
    for _ in 0..law["maxTurns"].as_u64().unwrap() {
        if retirement.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| { let demand = retirement.selected_demand(grant().maximum_copy_bytes)?; semio_framework_job::close_original_retained_step(cx, demand, |loan| { let result = retirement.step(loan); semio_framework_value::RetainedWorkOutcome { result, work: retirement.last_turn_work() } })?; Ok(()) }).unwrap();
    }
    assert!(retirement.terminal_is_empty());
    for _ in 0..law["maxTurns"].as_u64().unwrap() {
        if cursor.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| { let (poll, _) = cx.with_original_effect(grant(), |_, effect| cursor.close_step(effect))?.expect("funded refusal close"); if let RetainedWorkPoll::Complete(turn) = poll { cx.consume_retained(turn.result.expect("refused map closes"))?; cx.consume_fuel(u64::try_from(turn.work).unwrap()); } Ok(()) }).unwrap();
    }
    assert!(cursor.terminal_is_empty()); caller.retire(grant());
}
