//! 📋️ One turn of a nested vector binds as far as its grant allows instead of returning to the root after each leaf action.
use semio_framework_dsl_record_receiving_owned::{batch,DslOwnedReceivingField,OwnedFieldReceiving};
use semio_framework_dsl_record_ownership::FieldValue;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome,RetainedWorkPoll};
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:4096}}

#[test]
fn a_nested_vector_of_a_thousand_values_binds_in_few_turns(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let number=|key:&str|fixture[key].as_u64().unwrap() as usize;
    let expected:Vec<Vec<i64>>=(0..number("rows")).map(|row|(0..number("width")).map(|column|(row*number("width")+column) as i64).collect()).collect();
    let mut input=Some(FieldValue::List(expected.iter().map(|row|FieldValue::List(row.iter().map(|value|FieldValue::Int(*value)).collect())).collect()));
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(998),Generation(17),grant(),||Some(1),u64::MAX,1<<30);
    let mut cursor=<Vec<Vec<i64>>>::receiving_cursor();
    let mut output=None;
    let mut turns=0usize;
    let(mut items,mut copied,mut born,mut work)=(0usize,0usize,0usize,0u128);
    while output.is_none(){
        caller.turn(grant(),|cx|{
            let(poll,_)=cx.with_original_effect(grant(),|_,effect|if cursor.is_ready(){cursor.take_into(&mut output,effect).map_err(Into::into)}else{cursor.advance_local(&mut input,32768,effect)})?.expect("funded turn");
            let RetainedWorkPoll::Complete(turn)=poll else{panic!("local binding stayed pending")};
            let progress=turn.result.expect("binding turn");
            items+=progress.copied_items;copied+=progress.copied_bytes;born+=progress.retained_capacity_bytes;work+=turn.work;
            cx.consume_retained(progress)?;
            cx.consume_fuel(u64::try_from(turn.work).unwrap());
            Ok(())
        }).unwrap();
        turns+=1;
        assert!(turns<1_000_000,"binding does not finish");
    }
    assert_eq!(output.unwrap(),expected);
    let mut closing=0usize;
    while !cursor.terminal_is_empty(){
        caller.turn(grant(),|cx|{
            let(poll,_)=cx.with_original_effect(grant(),|_,effect|cursor.close_step(effect))?.expect("funded close");
            if let RetainedWorkPoll::Complete(turn)=poll{cx.consume_retained(turn.result.expect("close turn"))?;cx.consume_fuel(u64::try_from(turn.work).unwrap());}
            Ok(())
        }).unwrap();
        closing+=1;
        assert!(closing<1_000_000,"closing does not finish");
    }
    eprintln!("[vector turns] values={} bind={turns} close={closing} items={items} copied={copied} born={born} work={work}",number("rows")*number("width"));
    assert!(turns<=number("maximumTurns"),"{turns} turns");
    caller.retire(grant());
}

#[test]
fn a_later_action_that_stays_pending_resumes_under_the_next_grant(){
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(999),Generation(17),grant(),||Some(1),u64::MAX,1<<20);
    let(mut finished,mut pended)=(0usize,false);
    let mut offered=Vec::<usize>::new();
    let mut returned=Vec::<usize>::new();
    for items in [10,5]{
        let turn_grant=RetainedCloneGrant{maximum_items:items,..grant()};
        caller.turn(turn_grant,|cx|{
            let(poll,_)=cx.with_original_effect(turn_grant,|_,effect|batch(effect,|effect,_|{
                if finished==3{return None}
                offered.push(effect.grant().maximum_items);
                assert!(effect.performed(1).unwrap());
                if finished==1&&!pended{pended=true;return Some(RetainedWorkPoll::Pending{work:effect.performed_work()})}
                finished+=1;
                Some(RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneProgress{copied_items:1,..Default::default()}),work:effect.performed_work()}))
            }))?.expect("funded turn");
            let RetainedWorkPoll::Complete(turn)=poll else{panic!("a later pending action must not hide the earlier receipts")};
            let progress=turn.result.expect("batch turn");
            returned.push(progress.copied_items);
            cx.consume_retained(progress)?;
            cx.consume_fuel(u64::try_from(turn.work).unwrap());
            Ok(())
        }).unwrap();
    }
    assert_eq!(offered,[10,9,5,4]);
    assert_eq!(returned,[1,2]);
    assert_eq!(finished,3);
    caller.retire(grant());
}

#[test]
fn shared_utf8_vector_adopts_each_original_text_and_matches_serde(){
    use semio_framework_value::{SharedUtf8,retirement::controlled::ControlledRetirement};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/shared-utf8.json")).unwrap();
    let expected:Vec<&str>=fixture["entries"].as_array().unwrap().iter().map(|value|value.as_str().unwrap()).collect();
    let text:Vec<String>=expected.iter().map(|value|(*value).to_owned()).collect();
    let pointers:Vec<usize>=text.iter().map(|value|value.as_ptr() as usize).collect();
    let mut input=Some(FieldValue::List(text.into_iter().map(FieldValue::Text).collect()));
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(1000),Generation(19),grant(),||Some(1),u64::MAX,1<<30);
    let mut cursor=<Vec<SharedUtf8>>::receiving_cursor();
    let mut output=None;
    for _ in 0..100_000{
        if output.is_some(){break}
        caller.turn(grant(),|cx|{
            let(poll,_)=cx.with_original_effect(grant(),|_,effect|if cursor.is_ready(){cursor.take_into(&mut output,effect).map_err(Into::into)}else{cursor.advance_local(&mut input,32768,effect)})?.expect("funded turn");
            let RetainedWorkPoll::Complete(turn)=poll else{panic!("local binding stayed pending")};
            cx.consume_retained(turn.result.expect("binding turn"))?;
            cx.consume_fuel(u64::try_from(turn.work).unwrap());
            Ok(())
        }).unwrap();
    }
    let output=output.take().expect("shared text vector must finish");
    assert_eq!(output.iter().map(|value|value.as_str()).collect::<Vec<_>>(),expected);
    assert_eq!(output.iter().map(|value|value.as_ptr() as usize).collect::<Vec<_>>(),pointers);
    assert_eq!(serde_json::to_value(&output).unwrap(),fixture["entries"]);
    let mut retirement=ControlledRetirement::retain(output);
    for _ in 0..100_000{
        if retirement.terminal_is_empty(){break}
        caller.turn(grant(),|cx|{
            let demand=retirement.selected_demand(grant().maximum_copy_bytes)?;
            semio_framework_job::close_original_retained_step(cx,demand,|loan|{
                let result=retirement.step(loan);
                RetainedWorkOutcome{result,work:retirement.last_turn_work()}
            })?;
            Ok(())
        }).unwrap();
    }
    assert!(retirement.terminal_is_empty());
    for _ in 0..100_000{
        if cursor.terminal_is_empty(){break}
        caller.turn(grant(),|cx|{
            let(poll,_)=cx.with_original_effect(grant(),|_,effect|cursor.close_step(effect))?.expect("funded close");
            if let RetainedWorkPoll::Complete(turn)=poll{
                cx.consume_retained(turn.result.expect("close turn"))?;
                cx.consume_fuel(u64::try_from(turn.work).unwrap());
            }
            Ok(())
        }).unwrap();
    }
    assert!(cursor.terminal_is_empty());
    caller.retire(grant());
}
