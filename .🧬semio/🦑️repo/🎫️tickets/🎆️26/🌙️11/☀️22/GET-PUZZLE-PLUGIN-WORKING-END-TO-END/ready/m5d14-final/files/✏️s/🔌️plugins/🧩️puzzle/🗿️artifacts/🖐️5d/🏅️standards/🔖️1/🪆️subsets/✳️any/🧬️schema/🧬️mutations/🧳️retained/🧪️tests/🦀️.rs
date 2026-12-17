//! 🧪️ Funded retained Puzzle5d mutations: every funded leaf matches the cold path and its frozen case, every turn is exact against the heap observer, every cancellation closes to empty, and every leaf that is not funded yet refuses with an unsupported owner.
use protocol::{ColdMutation,RetainedDone as Done,RetainedReply as Reply,RetainedMutationCloseContext,RetainedMutationDecision,RetainedMutationPreparation};
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneStep};
use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory,OriginalRetirementFailure,RetainedAllocationEffect,RetirementDemand,ValueError};
use semio_framework_value_clone_source_testing::{FixtureSource,drive::{drive,drive_reply}};
use semio_os_kernel as protocol;
use semio_s_artifact_puzzle_5d_mut_any_5::{Puzzle5dSnapshot,standards::v1::subsets::any::schema::{diff::Puzzle5dDiff,document_records::{Puzzle5dFastener,Puzzle5dKindCompatibility,Puzzle5dPart,Puzzle5dTargetVolume},mutations::{Puzzle5dMutation,Puzzle5dMutationPreparation}}};
use std::sync::Arc;

const BODY:usize=4096;
const UNITS:u64=1<<20;
type Preparation=Puzzle5dMutationPreparation;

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
fn turn(ctx:&str,g:RetainedCloneGrant,units:u64,call:impl for<'r> FnMut(&mut RetainedAllocationEffect<'_>,Reply<'r>,bool)->Result<Done<'r>,ValueError>)->RetainedCloneStep{
    let outcome=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,units,|answer|match answer{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()},call)));
    match outcome{
        Ok(done)=>done.result.unwrap_or_else(|e|panic!("{ctx}: {e:?}")),
        Err(payload)=>panic!("{ctx}: {}",payload.downcast_ref::<String>().cloned().or_else(||payload.downcast_ref::<&str>().map(|t|t.to_string())).unwrap_or_default()),
    }
}
fn drain<T:RetireOwned>(value:T){
    let mut owner=ControlledRetirement::new(value).map_err(|(e,_)|e).unwrap();
    while !owner.terminal_is_empty(){
        let d=owner.next_demand(BODY).unwrap();
        let units=owner.next_computational_work(BODY).unwrap();
        let step=drive(grant(d),units,|effect|owner.step(BODY,effect)).result.unwrap_or_else(|_|panic!("original retirement turn refused"));
        assert!(step.progress().fits(grant(d)));
    }
}
fn corpus()->serde_json::Value{serde_json::from_str(include_str!("🔣️.json")).unwrap()}
macro_rules! rows{($ty:ty,$value:expr,$key:literal)=>{$value.get($key).and_then(|items|items.as_array()).map(|items|items.iter().map(|item|serde_json::from_value::<$ty>(item.clone()).unwrap()).collect::<Vec<$ty>>()).unwrap_or_default()}}
fn base()->Puzzle5dSnapshot{
    let law=corpus();let value=&law["base"];
    let mut shot=Puzzle5dSnapshot::default();
    shot.domain=value["domain"].as_str().unwrap().to_string();shot.label=value["label"].as_str().map(str::to_string);shot.meta.description=value["meta"]["description"].as_str().unwrap().to_string();
    shot.parts=rows!(Puzzle5dPart,value,"parts").into();shot.target_volumes=rows!(Puzzle5dTargetVolume,value,"targetVolumes");shot.fasteners=rows!(Puzzle5dFastener,value,"fasteners");shot.kind_compatibility=rows!(Puzzle5dKindCompatibility,value,"kindCompatibility");
    shot
}
fn factory()->Arc<dyn ArtifactOwnedValueRetirementFactory<Puzzle5dMutation>>{Arc::new(protocol::os_store::document_store_owners::BoundedArtifactRetirementFactory::new())}

struct Run{before:FixtureSource<Puzzle5dSnapshot>,command:FixtureSource<Puzzle5dMutation>,prep:Option<Preparation>,max:u64,body:usize,turns:usize}
impl Run{
    fn new(mutation:&Puzzle5dMutation,max:u64)->Self{Self{before:FixtureSource::from_owner(base()),command:FixtureSource::from_owner(mutation.clone()),prep:Some(Preparation::new()),max,body:BODY,turns:0}}
    fn state(&self,what:&str)->String{format!("{what} turn {} at {}",self.turns,self.prep.as_ref().map_or("closed".to_string(),|p|p.turn_state()))}
    fn with_body(mut self,body:usize)->Self{self.body=body;self}
    fn prep(&mut self)->&mut Preparation{self.prep.as_mut().unwrap()}
    fn decide_once(&mut self)->RetainedCloneStep{
        let max=self.max;let body=self.body;let ctx=self.state("decide");self.turns+=1;
        let d=self.prep.as_ref().unwrap().decision_demand(self.command.borrow(),self.before.borrow(),body,max).unwrap_or_else(|e|panic!("{ctx} quote: {e:?}"));
        let w=self.prep.as_ref().unwrap().decision_work_demand(self.command.borrow(),self.before.borrow(),body,max).unwrap_or_else(|e|panic!("{ctx} work quote: {e:?}"));
        assert!(w>0&&w<=max);
        for g in denied(d){
            let (c,b,p)=(&self.command,&self.before,self.prep.as_mut().unwrap());
            assert_eq!(turn(&ctx,g,w,|effect,reply,recover|p.decide_reply(c.borrow(),b.borrow(),body,max,effect,reply,recover)).progress(),Default::default());
            assert_eq!(p.decision_demand(c.borrow(),b.borrow(),body,max).unwrap(),d);
        }
        let (c,b,p)=(&self.command,&self.before,self.prep.as_mut().unwrap());
        let step=turn(&ctx,grant(d),w,|effect,reply,recover|p.decide_reply(c.borrow(),b.borrow(),body,max,effect,reply,recover));
        assert!(step.progress().fits(grant(d)));
        assert_eq!(step.progress().copied_bytes,d.copy_bytes);
        step
    }
    fn decide(&mut self)->usize{
        for turns in 1..turn_cap(){if matches!(self.decide_once(),RetainedCloneStep::Complete(_)){return turns}}
        panic!("decision stalled")
    }
    fn invert_once(&mut self,diff:&FixtureSource<Puzzle5dDiff>)->RetainedCloneStep{
        let max=self.max;let body=self.body;let ctx=self.state("invert");self.turns+=1;
        let d=self.prep.as_ref().unwrap().inverse_demand(self.command.borrow(),self.before.borrow(),diff.borrow(),body,max).unwrap_or_else(|e|panic!("{ctx} quote: {e:?}"));
        let w=self.prep.as_ref().unwrap().inverse_work_demand(self.command.borrow(),self.before.borrow(),diff.borrow(),body,max).unwrap_or_else(|e|panic!("{ctx} work quote: {e:?}"));
        assert!(w>0&&w<=max);
        for g in denied(d){
            let (c,b,p)=(&self.command,&self.before,self.prep.as_mut().unwrap());
            assert_eq!(turn(&ctx,g,w,|effect,reply,recover|p.inverse_reply(c.borrow(),b.borrow(),diff.borrow(),body,max,effect,reply,recover)).progress(),Default::default());
        }
        let (c,b,p)=(&self.command,&self.before,self.prep.as_mut().unwrap());
        let step=turn(&ctx,grant(d),w,|effect,reply,recover|p.inverse_reply(c.borrow(),b.borrow(),diff.borrow(),body,max,effect,reply,recover));
        assert!(step.progress().fits(grant(d)));
        assert_eq!(step.progress().copied_bytes,d.copy_bytes);
        step
    }
    fn invert(&mut self,diff:&FixtureSource<Puzzle5dDiff>)->usize{
        for turns in 1..turn_cap(){if matches!(self.invert_once(diff),RetainedCloneStep::Complete(_)){return turns}}
        panic!("inverse stalled")
    }
    fn close(&mut self){
        let body=self.body;let factory=factory();let ctx=self.state("close");
        let context=RetainedMutationCloseContext{mutations:&factory};
        let mut prep=self.prep.take().unwrap();
        prep.begin_close();
        let mut last=String::new();
        for _ in 0..4096{
            if prep.terminal_is_empty(){break}
            let d=prep.close_demand(context,body).unwrap();
            let w=prep.close_work_demand(context,body).unwrap();
            let ctx=format!("{ctx} then {} demand {d:?}",prep.turn_state());
            for g in denied(d){
                assert_eq!(turn(&ctx,g,w.max(1),|effect,reply,recover|prep.close_reply(context,None,body,effect,reply,recover)).progress(),Default::default());
            }
            let step=turn(&ctx,grant(d),w.max(1),|effect,reply,recover|prep.close_reply(context,None,body,effect,reply,recover));
            assert!(step.progress().fits(grant(d)));
            last=format!("demand {d:?} work {w} progress {:?}",step.progress());
        }
        assert!(prep.terminal_is_empty(),"{ctx}: closing left the preparation open, now {}, last close turn {last}",prep.turn_state());
        while !self.before.terminal_is_empty(){self.before.close_once().unwrap();}
        while !self.command.terminal_is_empty(){self.command.close_once().unwrap();}
    }
}

fn mutation(case:&serde_json::Value)->Puzzle5dMutation{serde_json::from_value(case["mutation"].clone()).unwrap_or_else(|e|panic!("{}: the fixture row is not a mutation: {e}",case["id"]))}
/// 🧮️ Turn cap of one decision or inverse: 16 plus 8 per byte of the whole fixture, the same rate as the body-size bound, so a stall is still caught.
fn turn_cap()->usize{16+8*corpus().to_string().len()}
/// 🔬️ The fixture cases, narrowed to the comma separated ids of `M5_CASES` when it is set.
fn cases()->Vec<serde_json::Value>{
    let only=std::env::var("M5_CASES").ok();
    corpus()["cases"].as_array().unwrap().iter().filter(|c|only.as_deref().is_none_or(|ids|ids.split(',').any(|id|c["id"]==id))).cloned().collect()
}
fn catalogue()->Vec<serde_json::Value>{corpus()["catalogue"].as_array().unwrap().clone()}

fn subset(actual:&serde_json::Value,expected:&serde_json::Value,at:&str){
    match (actual,expected){
        (_,serde_json::Value::Object(fields))=>for (key,value) in fields{subset(&actual[key],value,&format!("{at}.{key}"))},
        (serde_json::Value::Array(rows),serde_json::Value::Array(wanted))=>{assert_eq!(rows.len(),wanted.len(),"{at}: length");for (index,(row,want)) in rows.iter().zip(wanted).enumerate(){subset(row,want,&format!("{at}[{index}]"))}},
        (serde_json::Value::Number(number),serde_json::Value::Number(wanted))=>assert_eq!(number.as_f64(),wanted.as_f64(),"{at}"),
        (actual,other)=>assert_eq!(actual,other,"{at}"),
    }
}
fn same_messages(funded:&[protocol::MutationMessage],cold:&[protocol::MutationMessage],id:&str){
    assert_eq!(funded.len(),cold.len(),"{id}: message count");
    for (funded,cold) in funded.iter().zip(cold){
        assert_eq!(format!("{:?}",funded.level),format!("{:?}",cold.level),"{id}: message level");
        assert_eq!(format!("{:?}",funded.code),format!("{:?}",cold.code),"{id}: message code");
        assert_eq!(funded.message,cold.message,"{id}: message text");
    }
}
fn row_matches(actual:Option<serde_json::Value>,expected:&serde_json::Value,at:&str){
    match (actual,expected){
        (None,serde_json::Value::Null)=>{},
        (Some(actual),expected) if !expected.is_null()=>subset(&actual,expected,at),
        (actual,_)=>panic!("{at}: row presence differs from the frozen post: {actual:?}"),
    }
}
fn post_matches(post:&Puzzle5dSnapshot,expected:&serde_json::Value){
    for (table,fields) in expected.as_object().unwrap(){
        match table.as_str(){
            "doc"=>{subset(&serde_json::json!({"domain":post.domain,"label":post.label,"description":post.meta.description}),fields,"doc")}
            "parts"=>for (id,row) in fields.as_object().unwrap(){row_matches(post.parts.iter().find(|r|r.id==*id).map(|r|serde_json::to_value(r).unwrap()),row,id)},
            "targetVolumes"=>for (id,row) in fields.as_object().unwrap(){row_matches(post.target_volumes.iter().find(|r|r.id==*id).map(|r|serde_json::to_value(r).unwrap()),row,id)},
            "fasteners"=>for (id,row) in fields.as_object().unwrap(){row_matches(post.fasteners.iter().find(|r|r.id==*id).map(|r|serde_json::to_value(r).unwrap()),row,id)},
            "kindCompatibility"=>for (id,row) in fields.as_object().unwrap(){row_matches(post.kind_compatibility.iter().find(|r|format!("{}|{}",r.source,r.target)==*id).map(|r|serde_json::to_value(r).unwrap()),row,id)},
            _=>panic!("unknown table {table}"),
        }
    }
}

/// 🔬️ Runs the law on every case in a thread of its own with a large stack and reports every failing case id and panic text at once. See also [`cases`].
fn strict(law:fn(&serde_json::Value),all:Vec<serde_json::Value>){
    let total=all.len();
    let failed:Vec<String>=all.into_iter().filter_map(|case|{
        let id=case["id"].as_str().unwrap_or("?").to_string();
        let outcome=std::thread::Builder::new().stack_size(64<<20).spawn(move||law(&case)).unwrap().join();
        outcome.err().map(|e|format!("{id}: {}",e.downcast_ref::<String>().cloned().or_else(||e.downcast_ref::<&str>().map(|t|t.to_string())).unwrap_or_default()))
    }).collect();
    assert!(failed.is_empty(),"{} of {total} cases failed:\n{}",failed.len(),failed.join("\n"));
}

/// 🧾️ The document with its fasteners sorted by id: the cold inverse of a cascade reconnects the severed fasteners at the indexes of the base table, not in their base order, so cases flagged `undoReorders` compare up to that order.
fn by_fastener_id(mut shot:Puzzle5dSnapshot)->Puzzle5dSnapshot{shot.fasteners.sort_by(|a,b|a.id.cmp(&b.id));shot}

fn frozen(case:&serde_json::Value){
        let id=case["id"].as_str().unwrap();
        let m=mutation(case);
        let cold=<Puzzle5dMutation as ColdMutation<Puzzle5dSnapshot>>::diff(&m,&base());
        let mut run=Run::new(&m,UNITS);
        run.decide();
        let decision=run.prep().take_decision();
        match (case["verdict"].as_str().unwrap(),decision){
            ("admitted",RetainedMutationDecision::Admitted(diff,messages))=>{
                if case["docOnly"].as_bool()!=Some(true){assert_eq!(&diff,cold.diff(),"{id}: funded diff equals the cold diff")}
                let cold_post=protocol::apply_diff_cold(cold.diff(),&base()).unwrap();
                assert_eq!(messages.len() as u64,case["messages"].as_u64().unwrap(),"{id}: messages");
                if case["exactMessages"].as_bool()==Some(true){same_messages(&messages,cold.messages(),id)}
                let post=protocol::apply_diff_cold(&diff,&base()).unwrap();
                assert_eq!(post,cold_post,"{id}: the funded diff yields the cold document");
                post_matches(&post,&case["post"]);
                let source=FixtureSource::from_owner(diff);
                run.invert(&source);
                let rows=run.prep().take_inverse();
                assert_eq!(rows,serde_json::from_value::<Vec<Puzzle5dMutation>>(case["inverse"].clone()).unwrap(),"{id}: frozen inverse rows");
                assert_eq!(rows,<Puzzle5dMutation as ColdMutation<Puzzle5dSnapshot>>::inverse(&m,&base()).unwrap(),"{id}: cold inverse rows");
                let mut state=post.clone();
                for row in &rows{let outcome=<Puzzle5dMutation as ColdMutation<Puzzle5dSnapshot>>::diff(row,&state);state=protocol::apply_diff_cold(outcome.diff(),&state).unwrap();}
                if case["undoReorders"].as_bool()==Some(true){assert_eq!(by_fastener_id(state),by_fastener_id(base()),"{id}: undoing the inverse rows restores the document up to the order of the severed fasteners")}else{assert_eq!(state,base(),"{id}: undoing the inverse rows restores the document")}
                drain(rows);
                let mut source=source;
                while !source.terminal_is_empty(){source.close_once().unwrap();}
            },
            ("refused",RetainedMutationDecision::Refused(messages))=>{
                assert_eq!(messages.len() as u64,case["messages"].as_u64().unwrap(),"{id}: refusal messages");
                if case["exactMessages"].as_bool()==Some(true){same_messages(&messages,cold.messages(),id)}
            },
            _=>panic!("{id}: funded verdict differs from the frozen verdict"),
        }
        run.close();
    
}
#[test]
fn every_frozen_case_matches_the_cold_decision_and_inverse_with_exact_quotes() {strict(frozen,cases())}

fn halving(case:&serde_json::Value){
        let m=mutation(case);
        let mut full=Run::new(&m,UNITS);
        let mut half=Run::new(&m,UNITS/2);
        assert_eq!(full.decide(),half.decide(),"{}",case["id"]);
        let (a,b)=(full.prep().take_decision(),half.prep().take_decision());
        match (a,b){
            (RetainedMutationDecision::Admitted(x,_),RetainedMutationDecision::Admitted(y,_))=>{assert_eq!(x,y);drain(x);drain(y)},
            (RetainedMutationDecision::Refused(_),RetainedMutationDecision::Refused(_))=>{},
            _=>panic!("verdicts differ"),
        }
        full.close();half.close();
    
}
#[test]
fn halving_the_work_budget_changes_neither_the_turns_nor_the_outcome() {strict(halving,cases())}

/// 🔪️ The turns after which a cancellation is tried: every turn up to `CUTS`, and above that the first and last `CUTS/4` turns plus an even spread, so the cost stays linear in the turns per case while every phase boundary of a long case is still cut.
fn cuts(turns:usize)->Vec<usize>{
    const CUTS:usize=256;
    if turns<=CUTS{return (0..=turns).collect()}
    let edge=CUTS/4;let stride=turns.div_ceil(CUTS/2);
    let mut all:Vec<usize>=(0..=edge).chain((0..=turns).step_by(stride)).chain(turns-edge..=turns).collect();
    all.sort_unstable();all.dedup();all
}
fn cancelling(case:&serde_json::Value){
        let m=mutation(case);
        let turns={let mut run=Run::new(&m,UNITS);let t=run.decide();if let RetainedMutationDecision::Admitted(d,_)=run.prep().take_decision(){drain(d)}run.close();t};
        for cut in cuts(turns){
            let mut run=Run::new(&m,UNITS);
            for _ in 0..cut{run.decide_once();}
            run.close();
        }
        if case["verdict"]=="admitted"{
            let inverse_turns={
                let mut run=Run::new(&m,UNITS);run.decide();
                let RetainedMutationDecision::Admitted(diff,_)=run.prep().take_decision()else{panic!("admitted")};
                let source=FixtureSource::from_owner(diff);
                let t=run.invert(&source);
                drain(run.prep().take_inverse());
                let mut source=source;while !source.terminal_is_empty(){source.close_once().unwrap();}
                run.close();t
            };
            for cut in cuts(inverse_turns){
                let mut run=Run::new(&m,UNITS);run.decide();
                let cold=<Puzzle5dMutation as ColdMutation<Puzzle5dSnapshot>>::diff(&m,&base());
                let source=FixtureSource::from_owner(cold.diff().clone());
                for _ in 0..cut{run.invert_once(&source);}
                let mut source=source;while !source.terminal_is_empty(){source.close_once().unwrap();}
                run.close();
            }
        }
    
}
#[test]
fn cancelling_after_any_decision_or_inverse_turn_closes_to_empty() {strict(cancelling,cases())}

fn sizes(case:&serde_json::Value){
    for body in [1usize,2,64,4096]{
        let m=mutation(case);
        let mut run=Run::new(&m,UNITS).with_body(body);
        let turns=run.decide();
        assert!(turns<=16+8*(case.to_string().len()),"{} at body {body}: {turns} turns",case["id"]);
        if let RetainedMutationDecision::Admitted(diff,_)=run.prep().take_decision(){
            let source=FixtureSource::from_owner(diff);
            run.invert(&source);
            drain(run.prep().take_inverse());
            let mut source=source;while !source.terminal_is_empty(){source.close_once().unwrap();}
        }
        run.close();
    }
}
#[test]
fn every_body_size_finishes_within_a_bound_by_the_text_length() {strict(sizes,cases())}

const CATALOGUE:usize=41;

fn funded(case:&serde_json::Value){
    let m=mutation(case);
    let mut run=Run::new(&m,UNITS);
    let (c,b,p)=(&run.command,&run.before,run.prep.as_ref().unwrap());
    p.decision_demand(c.borrow(),b.borrow(),BODY,UNITS).unwrap_or_else(|e|panic!("no funded quote: {e:?}"));
    run.close();
}
#[test]
fn every_edit_type_of_the_catalogue_is_funded_and_closes_empty() {
    let mut tags=std::collections::BTreeSet::new();
    for case in cases().into_iter().chain(catalogue()){tags.insert(case["mutation"]["mutation"].as_str().unwrap().to_string());}
    assert_eq!(tags.len(),CATALOGUE,"the fixtures must name every edit type of the catalogue");
    strict(funded,cases().into_iter().chain(catalogue()).collect());
}
