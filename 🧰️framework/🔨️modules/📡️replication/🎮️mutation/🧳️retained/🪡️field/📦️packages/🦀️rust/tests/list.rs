//! 🧪️ Funded field list laws: equality with a plain Vec, exact grants, one-short grants change nothing, cancellation before every turn, and several counts, lengths and bodies.
mod lib{pub use semio_framework_replication_retained_field::*;pub use semio_framework_replication_retained_field::field::{Done,Flight,Reply};pub use semio_framework_value as value;}
#[path="../../../📚️list/🦀️.rs"]
mod list;

use lib::{Done,Reply};
use lib::value::retained_clone::{RetainedCloneGrant,RetainedCloneStep,RetainedCloneRef};
use lib::value::{OriginalRetirementFailure,RetainedAllocationEffect,RetirementDemand,ValueError};
use list::RetainedFieldList;
use semio_framework_value_clone_source_testing::{FixtureSource,drive::drive_reply};

const UNITS:u64=1<<20;
type List=RetainedFieldList<String,String>;

fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn denied(d:RetirementDemand)->Vec<RetainedCloneGrant>{
    let g=grant(d);
    let mut grants=vec![RetainedCloneGrant{maximum_items:0,..g}];
    if d.copy_bytes>0{grants.push(RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..g})}
    if d.capacity_bytes>0{grants.push(RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes-1,..g})}
    if d.release_bytes>0{grants.push(RetainedCloneGrant{maximum_release_bytes:d.release_bytes-1,..g})}
    if d.depth>0{grants.push(RetainedCloneGrant{maximum_depth:d.depth-1,..g})}
    grants
}
fn turn(g:RetainedCloneGrant,units:u64,call:impl for<'r> FnMut(&mut RetainedAllocationEffect<'_>,Reply<'r>,bool)->Result<Done<'r>,ValueError>)->RetainedCloneStep{
    drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,units,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},call).result.unwrap()
}
fn law()->serde_json::Value{serde_json::from_str(include_str!("list.json")).unwrap()}
fn texts(count:usize,length:usize)->Vec<String>{(0..count).map(|i|{let mut s=format!("t{i}-");while s.len()<length{s.push('x')}s.truncate(length.max(0));s}).collect()}
fn pick<'a>(source:&'a FixtureSource<Vec<String>>,at:usize)->RetainedCloneRef<'a,String>{source.borrow().project(at+1,move|v|&v[at])}
fn map(v:String,_:usize)->String{v}

fn step(list:&mut List,source:&FixtureSource<Vec<String>>,body:usize,check_denied:bool)->RetainedCloneStep{
    let src=list.needs_source().then(||pick(source,list.len()));
    let d=list.demand(src,body,UNITS).unwrap();
    let w=list.work_demand(src,body,UNITS).unwrap();
    let tag=7;
    assert!(w>0&&w<=UNITS);
    if check_denied{
        for g in denied(d){
            assert_eq!(turn(g,w,|e,r,rec|list.advance_reply(src,tag,body,UNITS,e,r,rec,None,map)).progress(),Default::default(),"one-short grant {g:?} changes nothing");
            assert_eq!(list.demand(src,body,UNITS).unwrap(),d);
        }
    }
    let step=turn(grant(d),w,|e,r,rec|list.advance_reply(src,tag,body,UNITS,e,r,rec,None,map));
    assert!(step.progress().fits(grant(d)));
    assert_eq!(step.progress().copied_bytes,d.copy_bytes);
    step
}
fn close(list:&mut List,body:usize){
    list.begin_close();
    for _ in 0..1<<16{
        if list.terminal_is_empty(){return}
        let d=list.close_demand(body).unwrap();
        let w=list.close_work_demand(body).unwrap().max(1);
        for g in denied(d){assert_eq!(turn(g,w,|e,r,rec|list.close_reply(None,body,e,r,rec)).progress(),Default::default())}
        let step=turn(grant(d),w,|e,r,rec|list.close_reply(None,body,e,r,rec));
        assert!(step.progress().fits(grant(d)));
    }
    panic!("close stalled")
}
fn drain(source:&mut FixtureSource<Vec<String>>){while !source.terminal_is_empty(){source.close_once().unwrap();}}

fn run(count:usize,length:usize,body:usize,cancel:Option<usize>,check_denied:bool)->usize{
    let plain=texts(count,length);
    let mut source=FixtureSource::from_owner(plain.clone());
    let mut list=List::new(count);
    let mut turns=0;
    while !list.is_done(){
        if cancel==Some(turns){close(&mut list,body);drain(&mut source);return turns}
        step(&mut list,&source,body,check_denied);
        turns+=1;
        assert!(turns<64+count*(32+3*length),"list stalled: count {count} length {length} body {body} rows {} turns {turns}",list.len());
    }
    assert_eq!(list.take_rows().unwrap(),plain,"funded list equals the plain Vec");
    assert!(list.terminal_is_empty());
    drain(&mut source);
    turns
}

#[test]
fn every_count_length_and_body_equals_the_plain_vec_with_exact_grants(){
    let law=law();
    let body=law["lanes"]["body"].as_u64().unwrap() as usize;
    for count in law["counts"].as_array().unwrap(){for length in law["lengths"].as_array().unwrap(){
        let (count,length)=(count.as_u64().unwrap() as usize,length.as_u64().unwrap() as usize);
        if count>65&&length>100{continue}
        run(count,length,body,None,count<=2);
    }}
    let lane=&law["lanes"];
    for body in law["bodies"].as_array().unwrap(){run(lane["count"].as_u64().unwrap() as usize,lane["length"].as_u64().unwrap() as usize,body.as_u64().unwrap() as usize,None,false);}
}

#[test]
fn work_per_turn_does_not_depend_on_the_count(){
    let body=4096;
    let work=|count:usize|{
        let mut source=FixtureSource::from_owner(texts(count,8));
        let mut list=List::new(count);
        let mut most=0;
        while !list.is_done(){
            let src=list.needs_source().then(||pick(&source,list.len()));
            most=most.max(list.work_demand(src,body,UNITS).unwrap());
            step(&mut list,&source,body,false);
        }
        drop(list.take_rows());
        drain(&mut source);
        most
    };
    assert_eq!(work(2),work(200));
}

#[test]
fn cancelling_before_every_turn_closes_to_empty(){
    let law=law();
    for count in law["cancelCounts"].as_array().unwrap(){
        let count=count.as_u64().unwrap() as usize;
        let turns=run(count,100,4096,None,false);
        for cut in 0..=turns{run(count,100,4096,Some(cut),false);}
    }
}

#[test]
fn a_backing_larger_than_one_page_is_reserved_exactly_and_returned_whole(){
    let count=200;
    assert!(count*std::mem::size_of::<String>()>4096);
    run(count,3,4096,None,false);
    run(count,3,4096,Some(1),false);
}

#[test]
fn a_nested_owner_element_clones_and_closes_through_the_same_slot(){
    type Nested=RetainedFieldList<Vec<String>,Vec<String>>;
    let plain:Vec<Vec<String>>=(0..5).map(|i|texts(i,6)).collect();
    let nested_map=|v:Vec<String>,_:usize|v;
    for cut in 0..3000{
        let mut source=FixtureSource::from_owner(plain.clone());
        let mut list=Nested::new(plain.len());
        let mut turns=0;
        let mut cancelled=false;
        while !list.is_done(){
            if cut==turns{
                list.begin_close();
                for _ in 0..1<<16{
                    if list.terminal_is_empty(){break}
                    let d=list.close_demand(4096).unwrap();
                    let w=list.close_work_demand(4096).unwrap().max(1);
                    let step=turn(grant(d),w,|e,r,rec|list.close_reply(None,4096,e,r,rec));
                    assert!(step.progress().fits(grant(d)));
                }
                assert!(list.terminal_is_empty());
                cancelled=true;
                break;
            }
            let src=list.needs_source().then(||source.borrow().project(list.len()+1,{let at=list.len();move|v|&v[at]}));
            let d=list.demand(src,4096,UNITS).unwrap();
            let w=list.work_demand(src,4096,UNITS).unwrap();
            let at=7;
            let step=turn(grant(d),w,|e,r,rec|list.advance_reply(src,at,4096,UNITS,e,r,rec,None,nested_map));
            assert!(step.progress().fits(grant(d)));
            assert_eq!(step.progress().copied_bytes,d.copy_bytes);
            turns+=1;
            assert!(turns<4000);
        }
        if !cancelled{
            assert_eq!(list.take_rows().unwrap(),plain);
            drain_nested(&mut source);
            return
        }
        drain_nested(&mut source);
    }
    panic!("never finished")
}
fn drain_nested(source:&mut FixtureSource<Vec<Vec<String>>>){while !source.terminal_is_empty(){source.close_once().unwrap();}}

fn tagged(v:String,tag:usize)->(usize,String){(tag,v)}
/// 🏷️ The tag a push starts with reaches the map function, and a changed tag in the middle of a push is refused without any effect.
#[test]
fn a_changed_tag_inside_a_push_is_refused_without_effect_and_the_first_tag_reaches_the_map(){
    let plain=texts(3,5000);
    let mut source=FixtureSource::from_owner(plain.clone());
    let mut list=RetainedFieldList::<String,(usize,String)>::new(3);
    let tags=[40usize,7,19];
    let mut refused=0;
    let mut at=0;
    while !list.is_done(){
        let src=list.needs_source().then(||pick(&source,list.len()));
        if src.is_some(){at=list.len()}
        let tag=tags[at];
        let d=list.demand(src,64,UNITS).unwrap();
        let w=list.work_demand(src,64,UNITS).unwrap();
        if src.is_some()&&list.tag_held(){
            let before=list.demand(src,64,UNITS).unwrap();
            let outcome=drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(grant(d),w,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},|e,r,rec|list.advance_reply(src,tag+1,64,UNITS,e,r,rec,None,tagged));
            assert!(format!("{:?}",outcome.result.as_ref().err().unwrap()).contains("changed its tag"));assert_eq!(list.demand(src,64,UNITS).unwrap(),before);refused+=1;
        }
        let step=turn(grant(d),w,|e,r,rec|list.advance_reply(src,tag,64,UNITS,e,r,rec,None,tagged));
        assert!(step.progress().fits(grant(d)));
    }
    assert!(refused>=3);
    let expected:Vec<(usize,String)>=plain.iter().zip(tags).map(|(v,tag)|(tag,v.clone())).collect();
    assert_eq!(list.take_rows().unwrap(),expected);
    assert!(list.terminal_is_empty());
    drain(&mut source);
}

/// 🈶️ Texts with multi-byte characters copy to the end under every body from 1 to 4.
#[test]
fn multi_byte_texts_finish_under_every_small_body(){
    let plain:Vec<String>=vec!["é".into(),"雪🧱é".into(),String::new(),"🧱🧱".into()];
    for body in 1..=4usize{
        let mut source=FixtureSource::from_owner(plain.clone());
        let mut list=List::new(plain.len());
        let mut turns=0;
        while !list.is_done(){
            let src=list.needs_source().then(||pick(&source,list.len()));
            let tag=7;
            let d=list.demand(src,body,UNITS).unwrap();
            let w=list.work_demand(src,body,UNITS).unwrap();
            assert!(w>0,"body {body} offers no fundable turn");
            let step=turn(grant(d),w,|e,r,rec|list.advance_reply(src,tag,body,UNITS,e,r,rec,None,map));
            assert!(step.progress().fits(grant(d)));
            turns+=1;assert!(turns<2000,"body {body} stalls");
        }
        assert_eq!(list.take_rows().unwrap(),plain);
        drain(&mut source);
    }
}

/// 🧪️ A bare literal refusal through the shared turn settlement measures no heap, so a refusal is clean by itself.
#[test]
fn a_bare_literal_refusal_through_conclude_measures_no_heap(){
    let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
    let outcome=drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,1,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},|e,r,_|{let base=e.performed_work();lib::conclude(e,base,Err(ValueError::literal(lib::value::ValueRefusalKind::InvariantViolated,"bare refusal").into()),0,|step:&RetainedCloneStep|step.progress(),r)});
    assert!(outcome.result.is_err());
}
