use crate::index::{Probe,Sorted,Sorter};
use semio_framework_test_fixtures::fixture_text;
use std::cell::Cell;
use std::collections::BTreeMap;

fn sort(keys:&[i64])->(Vec<usize>,usize,usize){
    let mut perm=Vec::with_capacity(keys.len());let mut buffer=Vec::with_capacity(keys.len());let mut sorter=Sorter::default();sorter.start(keys.len());
    let widest=Cell::new(0usize);let mut turns=0;
    loop{
        let calls=Cell::new(0usize);
        let state=sorter.step(&mut perm,&mut buffer,|row|{calls.set(calls.get()+1);keys[row]});
        widest.set(widest.get().max(calls.get()));turns+=1;
        if state==Sorted::Done{break}
    }
    (perm,turns,widest.get())
}

fn search(perm:&[usize],keys:&[i64],needle:i64)->(Option<usize>,usize,usize){
    let mut probe=Probe::default();probe.start(perm.len());let mut turns=0;let widest=Cell::new(0usize);
    loop{
        let calls=Cell::new(0usize);
        let step=probe.step(perm,|row|{calls.set(calls.get()+1);keys[row]},&needle);
        widest.set(widest.get().max(calls.get()));turns+=1;
        if let Some(found)=step{return (found,turns,widest.get())}
    }
}

fn classes(order:&[usize],keys:&[i64])->Vec<Vec<usize>>{
    let mut out:Vec<Vec<usize>>=Vec::new();
    for &row in order{match out.last_mut(){Some(last) if keys[last[0]]==keys[row]=>last.push(row),_=>out.push(vec![row])}}
    out
}

fn column(value:&serde_json::Value)->Vec<i64>{value.as_array().unwrap().iter().map(|v|v.as_i64().unwrap()).collect()}

/// 🔎️ The index orders ids exactly like the language-agnostic fixture and like a `BTreeMap` reference: stable by key, duplicates grouped in row order, first-equal lookup.
#[test]
fn sorted_index_matches_fixture_and_btreemap_reference(){
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../🧪️tests/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap(){
        let keys=column(&case["keys"]);
        let (order,_,_)=sort(&keys);
        let expected:Vec<usize>=case["order"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as usize).collect();
        assert_eq!(order,expected);
        let mut reference:BTreeMap<i64,Vec<usize>>=BTreeMap::new();
        for (row,key) in keys.iter().enumerate(){reference.entry(*key).or_default().push(row)}
        assert_eq!(order,reference.values().flatten().copied().collect::<Vec<_>>());
        let expected_classes:Vec<Vec<usize>>=case["classes"].as_array().unwrap().iter().map(|c|c.as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as usize).collect()).collect();
        assert_eq!(classes(&order,&keys),expected_classes);
        assert_eq!(classes(&order,&keys),reference.values().cloned().collect::<Vec<_>>());
        for (needle,found) in column(&case["needles"]).into_iter().zip(case["found"].as_array().unwrap()){
            let (got,_,_)=search(&order,&keys,needle);
            assert_eq!(got,found.as_u64().map(|v|v as usize));
            assert_eq!(got,reference.get(&needle).map(|rows|rows[0]));
        }
    }
}

/// ⏱️ Every call compares a bounded number of keys, and doubling the rows at most 2.5-folds the turns of a sort and adds one turn to a search.
#[test]
fn index_turns_stay_bounded_per_call_and_scale_within_two_and_a_half_per_doubling(){
    let mut previous:Option<usize>=None;let mut previous_search:Option<usize>=None;
    for n in [16usize,32,64,128,256,512,1024,2048]{
        let keys:Vec<i64>=(0..n as i64).map(|i|(i*7919)%251).collect();
        let (order,turns,widest)=sort(&keys);
        assert!(widest<=2,"a sort call compares at most two keys");
        if let Some(before)=previous{assert!(turns*10<=before*25,"sort turns {turns} for {n} exceed 2.5x of {before}")}
        previous=Some(turns);
        let (_,search_turns,search_widest)=search(&order,&keys,keys[n/2]);
        assert!(search_widest<=1,"a search call compares at most one key");
        if let Some(before)=previous_search{assert!(search_turns<=before+1,"search turns {search_turns} for {n} exceed {before}+1")}
        previous_search=Some(search_turns);
    }
}
