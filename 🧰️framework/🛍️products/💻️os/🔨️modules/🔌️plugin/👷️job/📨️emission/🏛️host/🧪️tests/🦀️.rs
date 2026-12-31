//! 🧪️ Genuine native host configuration sources match the neutral policy fixture and retain all physical owners.
use super::*;
use testkit::{grant,closing};
use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,OperationId,Generation};
use semio_framework_value::RetainedCloneGrant;
static RAW:Declaration<String>=Declaration{maximum_input_bytes:usize::MAX,maximum_output_bytes:usize::MAX,projection:Projection::RawText,mutation:Mutation::Text(|text|text)};
static PROCESS:Declaration<String>=Declaration{maximum_input_bytes:262144,maximum_output_bytes:24576,projection:Projection::Contributions(Contributions{maximum_depth:32,maximum_items:4096,maximum_string_bytes:16384,topic:"process.machines",app_id:"process3d-play",payload_fields:&["appId","moduleId","label","iconId","machinesJson"],require_complete_output:true,deduplicate_modules:false,excluded_module_ids:&[],maximum_modules:usize::MAX}),mutation:Mutation::Text(|text|text)};
static SOURCING:Declaration<String>=Declaration{maximum_input_bytes:262144,maximum_output_bytes:2048,projection:Projection::Contributions(Contributions{maximum_depth:32,maximum_items:4096,maximum_string_bytes:4096,topic:"sourcing.module",app_id:"sourcing-curation",payload_fields:&["appId","moduleId","label","typologyJson","kindsJson"],require_complete_output:false,deduplicate_modules:true,excluded_module_ids:&["beams","windows","slabs","reuse"],maximum_modules:8}),mutation:Mutation::Text(|text|text)};
fn clock()->Option<u64>{Some(1)}
fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(937),Generation(41),RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:4096},clock,u64::MAX,1<<24)}
fn turn<T>(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,g:RetainedCloneGrant,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->T{
    let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn_with_decoder(g,decoder,run));let progress=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));result.unwrap()
}
fn close(mut source:Option<Box<OriginalHostConfiguration<String>>>,mut output:Option<String>,mut caller:OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,g:RetainedCloneGrant){
    for step in 0..1000000{
        if source.is_none(){break}
        let owner=source.as_ref().unwrap();let step_grant=closing(g,if owner.terminal_is_empty(){OriginalHostConfiguration::<String>::release_demands()}else{owner.close_demands().unwrap()});
        turn(&mut caller,decoder,step_grant,|cx|cx.with_original_retirement(|cx|{
            if source.as_ref().unwrap().terminal_is_empty(){let d=OriginalHostConfiguration::<String>::release_demands();retired(cx,d,|_|{drop(source.take());Ok(RetainedCloneStep::Complete(receipt(d)))})?;}else{source.as_mut().unwrap().close_step(cx)?;}Ok(())
        }));assert!(step<999999,"native host owner close stalled");
    }
    if let Some(value)=output.as_ref(){let d=RetirementDemand{copy_bytes:size_of::<Option<String>>(),release_bytes:value.capacity(),depth:1,..Default::default()};turn(&mut caller,decoder,g,|cx|cx.with_original_retirement(|cx|{retired(cx,d,|_|{drop(output.take());Ok(RetainedCloneStep::Complete(receipt(d)))})?;Ok(())}));}
    while !decoder.terminal_is_empty(){let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(g,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(g.maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})));let progress=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));result.unwrap();}caller.retire(g);
}
#[test]
fn original_host_configuration_matches_all_neutral_policies_with_actual_native_custody(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap(){
        let declaration=match case["policy"].as_str().unwrap(){"raw"=>&RAW,"process"=>&PROCESS,"sourcing"=>&SOURCING,_=>unreachable!()};
        let g=grant(declaration,case["input"].as_str().unwrap().len());let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut args=Some(DslValue::object([("json".to_owned(),DslValue::String(case["input"].as_str().unwrap().to_owned()))]));let mut source=None;let mut admission=Default::default();
        for _ in 0..1000000{if turn(&mut caller,&mut decoder,g,|cx|OriginalHostConfiguration::admit(declaration,&mut args,cx,&mut admission,&mut source)){break}}assert!(source.is_some());assert!(args.is_none());
        let mut foreign=OriginalJobDecodeOwner::empty();turn(&mut caller,&mut foreign,g,|cx|{assert!(source.as_mut().unwrap().advance(cx).is_err());Ok(())});assert!(foreign.terminal_is_empty());
        let mut turns=0usize;let mut refused=false;
        for step in 0..1000000{
            if source.as_ref().unwrap().ready(){break}
            turns+=1;
            turn(&mut caller,&mut decoder,RetainedCloneGrant{maximum_items:0,..g},|cx|{assert!(!source.as_mut().unwrap().advance(cx)?);Ok(())});
            assert_eq!(caller.receipt(),RetainedCloneProgress::default());
            let advanced=turn(&mut caller,&mut decoder,g,|cx|Ok(source.as_mut().unwrap().advance(cx)));
            if let Err(failure)=advanced{
                let error=failure.primary_value().expect("typed output refusal");
                assert_eq!(error.kind,ValueRefusalKind::OwnershipLimit);
                assert_eq!(error.message,"host configuration exceeds its declared output extent");
                refused=true;
                break
            }
            assert!(step<999999,"native host source stalled at {}",case["name"]);
        }
        if let Some(maximum)=case["maximumTurns"].as_u64(){assert!(turns as u64<=maximum,"{} needed {turns} host turns, over {maximum}",case["name"]);}
        assert_eq!(refused,case["expected"].is_null(),"{}",case["name"]);
        let mut output=None;
        if refused{assert!(!source.as_ref().unwrap().ready())}else{
            turn(&mut caller,&mut decoder,g,|cx|{assert!(source.as_mut().unwrap().take_into(&mut output,cx)?);Ok(())});
            assert_eq!(output.as_deref(),case["expected"].as_str(),"{}",case["name"]);
        }
        close(source,output,caller,&mut decoder,g);
    }
}
#[test]
fn original_host_configuration_cancellation_keeps_all_accepted_source_owners_until_paid_release(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let text=fixture["cases"].as_array().unwrap().iter().find(|case|case["name"]=="process-addressed-host-order").unwrap()["input"].as_str().unwrap();
    for cut in [0,1,3,7,31,127,511]{
        let g=grant(&PROCESS,text.len());let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut args=Some(DslValue::object([("json".to_owned(),DslValue::String(text.to_owned()))]));let mut source=None;let mut admission=Default::default();for _ in 0..1000000{if turn(&mut caller,&mut decoder,g,|cx|OriginalHostConfiguration::admit(&PROCESS,&mut args,cx,&mut admission,&mut source)){break}}
        for _ in 0..cut{if source.as_ref().unwrap().ready(){break}turn(&mut caller,&mut decoder,g,|cx|source.as_mut().unwrap().advance(cx));}caller.cancel().cancel_now();close(source,None,caller,&mut decoder,g);
    }
}
fn settle_within_lifetime(declaration:&'static Declaration<String>,name:&str,text:&str,expected:Option<&str>,turn_fuel:u64,lifetime:u64,maximum_work:u64){
    let g=grant(declaration,text.len());let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut args=Some(DslValue::object([("json".to_owned(),DslValue::String(text.to_owned()))]));let mut source=None;let mut admission=Default::default();
    for _ in 0..1000000{if turn(&mut caller,&mut decoder,g,|cx|OriginalHostConfiguration::admit(declaration,&mut args,cx,&mut admission,&mut source)){break}}
    caller.renew_each_turn(turn_fuel,lifetime);
    let mut spent=0u128;let mut refused=false;
    for _ in 0..1000000{
        if source.as_ref().unwrap().ready(){break}
        let advanced=turn(&mut caller,&mut decoder,g,|cx|{let done=source.as_mut().unwrap().advance(cx);spent+=cx.original_work_units_spent();Ok(done)});
        if let Err(failure)=advanced{
            let error=failure.primary_value().expect("typed output refusal");
            assert_eq!(error.kind,ValueRefusalKind::OwnershipLimit);
            assert_eq!(error.message,"host configuration exceeds its declared output extent");
            refused=true;
            break
        }
    }
    assert!(spent<=u128::from(maximum_work),"{name} spent {spent} work units over {maximum_work}");
    assert_eq!(refused,expected.is_none(),"{name}");
    let mut output=None;
    if refused{assert!(!source.as_ref().unwrap().ready())}else{
        turn(&mut caller,&mut decoder,g,|cx|{assert!(source.as_mut().unwrap().take_into(&mut output,cx)?);Ok(())});
        assert_eq!(output.as_deref(),expected);
    }
    close(source,output,caller,&mut decoder,g);
}
#[test]
fn a_large_pack_settles_within_its_operation_lifetime_fuel(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let(turn_fuel,lifetime)=(fixture["turnFuel"].as_u64().unwrap(),fixture["lifetimeFuel"].as_u64().unwrap());
    for case in fixture["cases"].as_array().unwrap().iter().filter(|case|case["maximumWorkUnits"].is_u64()){
        settle_within_lifetime(&PROCESS,case["name"].as_str().unwrap(),case["input"].as_str().unwrap(),case["expected"].as_str(),turn_fuel,lifetime,case["maximumWorkUnits"].as_u64().unwrap());
    }
    for case in fixture["generatedCases"].as_array().unwrap(){
        let text=case["unit"].as_str().unwrap().repeat(case["times"].as_u64().unwrap() as usize);
        settle_within_lifetime(&RAW,case["name"].as_str().unwrap(),&text,Some(&text),turn_fuel,lifetime,case["maximumWorkUnits"].as_u64().unwrap());
    }
}

#[test]
fn original_host_configuration_refuses_oversize_without_emitting_empty() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("oversize.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap(){
        let text=format!("{}{}", " ".repeat(case["prefixSpaces"].as_u64().unwrap() as usize),case["input"].as_str().unwrap());
        let declaration=match case["policy"].as_str().unwrap(){"process"=>&PROCESS,"sourcing"=>&SOURCING,_=>unreachable!()};let g=grant(declaration,text.len());let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut args=Some(DslValue::object([("json".to_owned(),DslValue::String(text))]));let mut source=None;let mut admission=Default::default();
        for _ in 0..1000000{if turn(&mut caller,&mut decoder,g,|cx|OriginalHostConfiguration::admit(declaration,&mut args,cx,&mut admission,&mut source)){break}}
        let mut output=None;
        if case["outcome"]=="refused" {
            let mut refused=false;
            for _ in 0..1000000{turn(&mut caller,&mut decoder,g,|cx|{refused=source.as_mut().unwrap().advance(cx).is_err();Ok(())});assert!(!source.as_ref().unwrap().ready());if refused{break}}
            assert!(refused,"oversize input was not refused");
        } else {
            for _ in 0..1000000{if source.as_ref().unwrap().ready(){break}turn(&mut caller,&mut decoder,g,|cx|source.as_mut().unwrap().advance(cx));}
            turn(&mut caller,&mut decoder,g,|cx|{assert!(source.as_mut().unwrap().take_into(&mut output,cx)?);Ok(())});
            assert_eq!(output.as_deref(),Some("[]"));
        }
        close(source,output,caller,&mut decoder,g);
    }
}


#[test]
fn structured_original_source_filters_and_retires_under_caller_custody(){
    use crate::structured::source::StructuredContributionSource as Source;
    fn record(machine:bool)->DslValue{
        let mut payload=vec![("appId".to_owned(),DslValue::String("process3d-play".to_owned()))];
        if machine{payload.extend([("moduleId".to_owned(),DslValue::String("wood".to_owned())),("label".to_owned(),DslValue::String("Wood".to_owned())),("iconId".to_owned(),DslValue::String("beam".to_owned())),("machinesJson".to_owned(),DslValue::String("[]".to_owned()))]);}
        else{payload.push(("toolsJson".to_owned(),DslValue::String("[]".to_owned())));}
        DslValue::object([("pluginId".to_owned(),DslValue::String("wood".to_owned())),("topicContribution".to_owned(),DslValue::object([("topic".to_owned(),DslValue::String("process.machines".to_owned())),("payload".to_owned(),DslValue::Object(payload))]))])
    }
    let policy=match PROCESS.projection{Projection::Contributions(policy)=>policy,_=>unreachable!()};
    for mode in 0..6{
        let mut rows:Vec<_>=(0..87).map(|_|record(false)).collect();rows.extend((0..4).map(|_|record(true)));
        if mode==4{
            let nested=(0..35).fold(DslValue::Null,|value,_|DslValue::Array(vec![value]));
            rows[0]=DslValue::object([
                ("pluginId".to_owned(),DslValue::String("tools".to_owned())),
                ("topicContribution".to_owned(),DslValue::object([
                    ("topic".to_owned(),DslValue::String("process.machines".to_owned())),
                    ("payload".to_owned(),DslValue::object([("toolsJson".to_owned(),nested)])),
                ])),
            ]);
        }
        let mut source_policy=policy;if mode==5{source_policy.maximum_items=100;}

        let mut args=Some(DslValue::object([("entries".to_owned(),DslValue::Array(rows))]));
        let g=grant(&PROCESS,8192);let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut source=None;let mut admission=Default::default();
        for _ in 0..1000000{if turn(&mut caller,&mut decoder,g,|cx|Source::admit(source_policy,if mode==3{32}else{8388608},524288,4194304,&mut args,cx,&mut admission,&mut source)){break}}
        assert!(args.is_none());assert!(source.is_some());
        let mut foreign=OriginalJobDecodeOwner::empty();turn(&mut caller,&mut foreign,g,|cx|{assert!(source.as_mut().unwrap().advance(cx).is_err());Ok(())});
        if mode==1{caller.cancel().cancel_now();}else if mode>=3{
            let mut refused=false;
            for _ in 0..1000000 {
                let (turn, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(||
                    caller.turn_with_decoder(g, &mut decoder, |cx| Ok(source.as_mut().unwrap().advance(cx))));
                let result = turn.unwrap();
                let receipt = caller.receipt();
                assert_eq!(
                    (heap.requested_bytes, heap.released_bytes),
                    (receipt.retained_capacity_bytes, receipt.released_bytes),
                    "structured input mode {mode}: {result:?}",
                );
                if result.is_err() { refused = true; break; }
            }
            assert!(refused);assert!(source.as_ref().unwrap().entries().is_none());
        }else{
            for _ in 0..1000000{if turn(&mut caller,&mut decoder,g,|cx|source.as_mut().unwrap().advance(cx)){break}}
            let original=source.as_ref().unwrap();assert_eq!(original.entries().unwrap().len(),91);
            assert_eq!((0..91).filter(|index|original.selected_entry(*index).is_some()).count(),4);
            for _ in 0..1000000{if turn(&mut caller,&mut decoder,g,|cx|source.as_mut().unwrap().advance_entry(87,cx)){break}}
            assert_eq!(source.as_ref().unwrap().entry_text(),Some(r#"[{"pluginId":"wood","topicContribution":{"topic":"process.machines","payload":{"appId":"process3d-play","moduleId":"wood","label":"Wood","iconId":"beam","machinesJson":"[]"}}}]"#));
            for step in 0..1000000{
                if mode==2&&source.as_ref().unwrap().completed_entries()>0{caller.cancel().cancel_now();break}
                if turn(&mut caller,&mut decoder,g,|cx|source.as_mut().unwrap().advance_catalog(cx)){break}
                assert!(step<999999,"structured catalog stalled");
            }
            if mode==0{assert_eq!(source.as_ref().unwrap().catalog_entries().unwrap().len(),4);}else{assert!(source.as_ref().unwrap().catalog_entries().is_none());}


        }
        for step in 0..1000000{
            if source.is_none(){break}
            let owner=source.as_ref().unwrap();let next=closing(g,if owner.terminal_is_empty(){Source::release_demands()}else{owner.close_demands().unwrap()});
            turn(&mut caller,&mut decoder,next,|cx|cx.with_original_retirement(|cx|{
                if source.as_ref().unwrap().terminal_is_empty(){let d=Source::release_demands();retired(cx,d,|_|{drop(source.take());Ok(RetainedCloneStep::Complete(receipt(d)))})?;}else{source.as_mut().unwrap().close_step(cx)?;}Ok(())
            }));assert!(step<999999,"structured source retirement stalled");
        }
        while !decoder.terminal_is_empty(){let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(g,|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(g.maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})));let progress=caller.receipt();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));result.unwrap();}
        caller.retire(g);
    }
}

#[test]
fn structured_public_host_cancellation_retires_partial_shared_catalog(){
    static STRUCTURED:Declaration<String>=Declaration{
        maximum_input_bytes:8388608,maximum_output_bytes:4194304,
        projection:Projection::ContributionEntries(Contributions{
            maximum_depth:32,maximum_items:4096,maximum_string_bytes:16384,topic:"process.machines",app_id:"process3d-play",
            payload_fields:&["appId","moduleId","label","iconId","machinesJson"],require_complete_output:true,
            deduplicate_modules:false,excluded_module_ids:&[],maximum_modules:4,
        }),
        mutation:Mutation::Entries(|_|panic!("cancelled catalog must not publish")),
    };
    let payload=DslValue::object([
        ("appId".to_owned(),DslValue::String("process3d-play".to_owned())),
        ("moduleId".to_owned(),DslValue::String("wood".to_owned())),
        ("label".to_owned(),DslValue::String("Wood".to_owned())),
        ("iconId".to_owned(),DslValue::String("beam".to_owned())),
        ("machinesJson".to_owned(),DslValue::String("x".repeat(4096))),
    ]);
    let record=DslValue::object([
        ("pluginId".to_owned(),DslValue::String("wood".to_owned())),
        ("topicContribution".to_owned(),DslValue::object([
            ("topic".to_owned(),DslValue::String("process.machines".to_owned())),
            ("payload".to_owned(),payload),
        ])),
    ]);
    let mut args=Some(DslValue::object([("entries".to_owned(),DslValue::Array(vec![record.clone(),record.clone(),record.clone(),record]))]));
    let g=grant(&STRUCTURED,8192);let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut source=None;let mut admission=Default::default();
    for _ in 0..1000000{if turn(&mut caller,&mut decoder,g,|cx|OriginalHostConfiguration::admit(&STRUCTURED,&mut args,cx,&mut admission,&mut source)){break}}
    assert!(args.is_none());
    for step in 0..1000000{
        if source.as_ref().unwrap().structured.as_ref().is_some_and(|inner|inner.completed_entries()>0){break}
        turn(&mut caller,&mut decoder,g,|cx|source.as_mut().unwrap().advance(cx));
        assert!(step<999999,"structured public host did not stage a unit");
    }
    assert!(!source.as_ref().unwrap().ready());caller.cancel().cancel_now();
    turn(&mut caller,&mut decoder,g,|cx|{assert!(source.as_mut().unwrap().advance(cx).is_err());Ok(())});
    close(source,None,caller,&mut decoder,g);
}
