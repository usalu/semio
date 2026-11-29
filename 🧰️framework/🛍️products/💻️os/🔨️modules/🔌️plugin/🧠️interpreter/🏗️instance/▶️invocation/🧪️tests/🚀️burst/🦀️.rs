use super::*;
use semio_framework_test_fixtures::fixture_text;

struct Run{values:Option<Vec<Value>>,posted:u64,used:u64,ledger:[u64;20]}

fn fixture()->(Vec<u8>,Vec<(i32,i32)>){
    let json:serde_json::Value=serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🧭️burst-control.json")).expect("burst control fixture matches its language-neutral schema");
    assert_eq!(json["version"],1);
    let bytes=json["moduleHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();
    let cases=json["cases"].as_array().unwrap().iter().map(|case|(case["argument"].as_i64().unwrap() as i32,case["expected"].as_i64().unwrap() as i32)).collect();
    (bytes,cases)
}

fn run(bytes:&[u8],argument:i32,fuel:u64)->Run{
    let module=Arc::new(CoreModule::parse(bytes).unwrap());
    let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:8_000_000,maximum_capacity_bytes:8_000_000,maximum_release_bytes:8_000_000,maximum_depth:16};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(199),Generation(1),stock,clock,10_000_000,4_000_000_000);
    let mut epoch=1;
    let mut owner=caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;CoreInstanceOpening::begin(&module,cx)}).unwrap().unwrap();
    while !owner.resources_ready(){epoch+=1;caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;owner.advance(&module,cx)}).unwrap();}
    epoch+=1;
    assert!(caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;owner.begin_function_step(&module,0,&[Value::I32(argument)],cx)}).unwrap());
    let(mut posted,mut used)=(0,0);
    for _ in 0..10_000_000{
        epoch+=1;
        let(call,spent)=caller.turn(stock,|cx|{
            cx.bind_original_source_epoch(epoch)?;
            let input=RetainedTurnInput{grant:cx.retained_grant(),..RetainedTurnInput::borrow_original(cx)?};
            let before=cx.fuel_remaining();
            let call=owner.advance_scalar(&module,OriginalGuestExecutionBudget{input,fuel,deadline_us:cx.deadline_us()},cx)?;
            Ok((call,before-cx.fuel_remaining()))
        }).unwrap();
        posted+=spent;used+=call.execution.spent_fuel.unwrap();
        if call.result.unwrap()==CoreOriginalInvocationStatus::Complete{break}
    }
    let values=owner.invocation_values().map(<[Value]>::to_vec);
    let ledger=owner.retained_ledger_snapshot();
    for _ in 0..64{if owner.terminal_is_empty(){break}epoch+=1;caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;owner.close_step(&module,cx)}).unwrap();}
    assert!(owner.terminal_is_empty());
    caller.retire(stock);
    Run{values,posted,used,ledger}
}

/// 🚀️ Law: the burst posts the very fuel, counts the very instructions and leaves the very retained ledger as the one-instruction path on structured control, calls and returns.
#[test]
fn burst_control_matches_the_single_instruction_path_exactly(){
    let(bytes,cases)=fixture();
    for(argument,expected)in cases{
        let(slow,..)=trace::capture(||run(&bytes,argument,1_000_000));
        for fuel in [1,5,1_000_000]{
            let fast=run(&bytes,argument,fuel);
            assert_eq!(fast.values,Some(vec![Value::I32(expected)]),"result for {argument}");
            assert_eq!(fast.values,slow.values);
            assert_eq!(fast.posted,slow.posted,"posted fuel for {argument} at {fuel} per call");
            assert_eq!(fast.used,slow.used,"admitted instructions for {argument} at {fuel} per call");
            assert_eq!(fast.ledger,slow.ledger,"retained ledger for {argument} at {fuel} per call");
        }
    }
}
