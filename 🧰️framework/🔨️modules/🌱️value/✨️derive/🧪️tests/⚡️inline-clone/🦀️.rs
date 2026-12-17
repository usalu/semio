//! ⚡️ A derived record funds as many small leaf fields as one turn admits: turns scale with bytes, not with field count.
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value_retained_clone::*;
#[path="../../../🧬️retained-clone/🧬️contract/🧪️tests/⏱️effect/🦀️.rs"]
mod effect;

#[derive(semio_framework_value_derive::RetireOwned,semio_framework_value_derive::RetainedClone,serde::Serialize)]
struct Labels{a:String,b:String,c:String,d:String,e:String,f:String,g:String,h:String}

#[derive(semio_framework_value_derive::RetireOwned,semio_framework_value_derive::RetainedClone,serde::Serialize)]
struct Mixed{id:String,kind:Option<String>,x:f64,y:f64,radius:Option<f64>,hidden:Option<bool>,visible:Option<bool>}

type Text=semio_framework_value::paged::PagedUtf8<{usize::MAX}>;

#[derive(semio_framework_value_derive::RetireOwned,semio_framework_value_derive::RetainedClone)]
struct Paged{id:Text,kind:Option<Text>,text:Text,empty:Text,tags:semio_framework_value_persistent::list::PagedList<String,{usize::MAX}>}

#[derive(semio_framework_value_derive::RetireOwned,semio_framework_value_derive::RetainedClone)]
struct Recursive{text:String,next:Option<Box<Recursive>>}

#[derive(semio_framework_value_derive::RetireOwned,semio_framework_value_derive::RetainedClone)]
struct Wide{value:String}

fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}

fn clone_turns<T:RetainedClone+RetireOwned+Sync>(value:T,law:&serde_json::Value)->(usize,T){
    let body=law["bodyBytes"].as_u64().unwrap() as usize;let cpu=law["maximumWork"].as_u64().unwrap();
    let (mut source,_,_)=effect::admit(value);let mut cursor=T::retained_clone_cursor();let mut turns=0;
    loop{
        turns+=1;assert!(turns<=law["maximumTurns"].as_u64().unwrap() as usize,"clone did not complete within its turn bound");
        let demand=cursor.advance_demands(source.borrow(),body,cpu).unwrap();let quote=cursor.advance_work_demand(source.borrow(),body,cpu).unwrap();let funded=grant(demand);
        assert!(law["unbounded"].as_bool()==Some(true)||demand.copy_bytes+demand.capacity_bytes<=body,"turn quote {demand:?} exceeds the {body} byte grant");
        let turn=effect::advance(&mut cursor,source.borrow(),body,cpu,funded);assert_eq!(turn.work,u128::from(quote),"performed work differs from the quote");
        let step=turn.result.unwrap();assert!(step.progress().fits(funded));assert!(matches!(step,RetainedCloneStep::Complete(_))||step.progress()!=RetainedCloneProgress::default()||turn.work>0,"turn {turns} made no progress under {demand:?} quote {quote}");
        if matches!(step,RetainedCloneStep::Complete(_)){break}
    }
    let handoff=grant(cursor.take_demand().unwrap());let taken=effect::take(&mut cursor,handoff);let (output,_)=taken.result.unwrap().expect("clone output");
    let started=cursor.begin_close_demand().unwrap();effect::begin_close_paid(&mut cursor,grant(started)).result.unwrap();
    for _ in 0..4096{if cursor.terminal_is_empty(){break}let d=cursor.close_demands(body).unwrap();effect::close_step(&mut cursor,grant(d)).result.unwrap();}
    assert!(cursor.terminal_is_empty());drop(cursor);
    for _ in 0..4096{if source.terminal_is_empty(){break}let d=source.next_close_demand(body).unwrap();let g=grant(d);effect::driven(g,|e|source.close_step(body,e)).0.result.unwrap();}
    assert!(source.terminal_is_empty());
    (turns,output)
}

#[test]
fn a_record_of_small_strings_clones_in_one_funded_turn_after_its_source_binding(){
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/⚡️inline-clone/🔣️.json")).unwrap();
    let l=law["labels"].as_array().unwrap().iter().map(|v|v.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let value=Labels{a:l[0].clone(),b:l[1].clone(),c:l[2].clone(),d:l[3].clone(),e:l[4].clone(),f:l[5].clone(),g:l[6].clone(),h:l[7].clone()};
    let expected=serde_json::to_value(&value).unwrap();
    let (turns,output)=clone_turns(value,&law);
    assert_eq!(serde_json::to_value(&output).unwrap(),expected);
    assert_eq!(expected,serde_json::json!({"a":l[0],"b":l[1],"c":l[2],"d":l[3],"e":l[4],"f":l[5],"g":l[6],"h":l[7]}));
    assert!(turns<=law["turns"]["labels"].as_u64().unwrap() as usize,"8 short strings took {turns} turns");
}

#[test]
fn scalars_and_optional_leaves_share_the_same_funded_turn_with_their_strings(){
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/⚡️inline-clone/🔣️.json")).unwrap();
    let m=&law["mixed"];
    let value=Mixed{id:m["id"].as_str().unwrap().into(),kind:m["kind"].as_str().map(Into::into),x:m["x"].as_f64().unwrap(),y:m["y"].as_f64().unwrap(),radius:m["radius"].as_f64(),hidden:m["hidden"].as_bool(),visible:m["visible"].as_bool()};
    let expected=serde_json::to_value(&value).unwrap();
    let (turns,output)=clone_turns(value,&law);
    assert_eq!(serde_json::to_value(&output).unwrap(),expected);
    assert!(turns<=law["turns"]["mixed"].as_u64().unwrap() as usize,"a mixed record took {turns} turns");
}

#[test]
fn paged_text_and_empty_lists_share_the_same_funded_turn(){
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/⚡️inline-clone/🔣️.json")).unwrap();
    let p=&law["paged"];
    let text=|key:&str|Text::try_from_str(p[key].as_str().unwrap()).unwrap();
    let value=Paged{id:text("id"),kind:Some(text("kind")),text:text("text"),empty:text("empty"),tags:Default::default()};
    let (turns,output)=clone_turns(value,&law);
    for (cloned,key) in [(&output.id,"id"),(output.kind.as_ref().unwrap(),"kind"),(&output.text,"text"),(&output.empty,"empty")]{assert_eq!(cloned.to_string(),p[key].as_str().unwrap());assert_eq!(cloned.len(),p[key].as_str().unwrap().len());}
    assert!(output.tags.is_empty());
    assert!(turns<=law["turns"]["paged"].as_u64().unwrap() as usize,"a paged record took {turns} turns");
}

fn unbounded()->serde_json::Value{serde_json::json!({"bodyBytes":4096,"maximumWork":1048576,"maximumTurns":100000,"unbounded":true})}

#[test]
fn a_string_within_a_turn_clones_after_its_binding(){
    let (_,wide)=clone_turns(Wide{value:"generic".repeat(128)},&unbounded());
    assert_eq!(wide.value,"generic".repeat(128));
}

#[test]
fn a_string_beyond_one_turn_still_completes_through_its_cursor(){
    let (_,huge)=clone_turns(Wide{value:"x".repeat(9000)},&unbounded());
    assert_eq!(huge.value.len(),9000);
}

fn recursive(depth:usize)->usize{
    let mut value=Recursive{text:"leaf".into(),next:None};
    for index in 0..depth{value=Recursive{text:format!("node-{index}"),next:Some(Box::new(value))}}
    let (_,copied)=clone_turns(value,&unbounded());
    let mut count=0;let mut cursor=Some(&copied);while let Some(node)=cursor{count+=1;cursor=node.next.as_deref();}
    count
}

#[test]
fn a_recursive_record_of_depth_three_completes(){assert_eq!(recursive(3),4)}
#[test]
fn a_recursive_record_of_depth_six_completes(){assert_eq!(recursive(6),7)}
#[test]
fn a_recursive_record_of_depth_thirty_completes(){assert_eq!(recursive(30),31)}
