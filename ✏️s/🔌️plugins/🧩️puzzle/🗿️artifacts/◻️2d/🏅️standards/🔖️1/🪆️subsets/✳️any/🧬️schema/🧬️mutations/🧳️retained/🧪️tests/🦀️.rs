//! 🧪️ Funded retained Puzzle2d mutations: every frozen case matches the cold path, every turn is exact against the heap observer, and every cancellation closes to empty.
use protocol::{ColdMutation,RetainedDone as Done,RetainedReply as Reply,RetainedMutationCloseContext,RetainedMutationDecision,RetainedMutationPreparation};
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneStep};
use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory,OriginalRetirementFailure,RetainedAllocationEffect,RetirementDemand,ValueError};
use semio_framework_value_clone_source_testing::{FixtureSource,drive::{drive,drive_reply}};
use semio_os_kernel as protocol;
use semio_s_artifact_puzzle_2d_mutations::{Puzzle2dSnapshot,standards::v1::subsets::any::schema::{diff::Puzzle2dDiff,mutations::{KINDS,Puzzle2dMutation,Puzzle2dMutationPreparation}}};
use std::sync::Arc;

const BODY:usize=4096;
const UNITS:u64=1<<20;
type Preparation=Puzzle2dMutationPreparation;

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
fn base()->Puzzle2dSnapshot{serde_json::from_value(corpus()["base"].clone()).unwrap()}
fn factory()->Arc<dyn ArtifactOwnedValueRetirementFactory<Puzzle2dMutation>>{Arc::new(protocol::os_store::document_store_owners::BoundedArtifactRetirementFactory::new())}

struct Run{before:FixtureSource<Puzzle2dSnapshot>,command:FixtureSource<Puzzle2dMutation>,prep:Option<Preparation>,max:u64,body:usize,size:usize}
impl Run{
    fn new(mutation:&Puzzle2dMutation,max:u64)->Self{Self{before:FixtureSource::from_owner(base()),command:FixtureSource::from_owner(mutation.clone()),prep:Some(Preparation::new()),max,body:BODY,size:format!("{mutation:?}{:?}",base()).len()}}
    fn with_body(mut self,body:usize)->Self{self.body=body;self}
    fn on(mut self,b:Puzzle2dSnapshot)->Self{let rows=<Puzzle2dMutation as ColdMutation<Puzzle2dSnapshot>>::inverse(self.command.borrow().get(),&b).map_or(0,|rows|rows.len());self.size=self.size.max(format!("{b:?}").len())+rows*std::mem::size_of::<Puzzle2dMutation>();self.before=FixtureSource::from_owner(b);self}
    fn prep(&mut self)->&mut Preparation{self.prep.as_mut().unwrap()}
    fn decide_once(&mut self)->RetainedCloneStep{
        let max=self.max;let body=self.body;
        let d=self.prep.as_ref().unwrap().decision_demand(self.command.borrow(),self.before.borrow(),body,max).unwrap();
        let w=self.prep.as_ref().unwrap().decision_work_demand(self.command.borrow(),self.before.borrow(),body,max).unwrap();
        assert!(w>0&&w<=max);
        for g in denied(d){
            let (c,b,p)=(&self.command,&self.before,self.prep.as_mut().unwrap());
            assert_eq!(turn(g,w,|effect,reply,recover|p.decide_reply(c.borrow(),b.borrow(),body,max,effect,reply,recover)).progress(),Default::default());
            assert_eq!(p.decision_demand(c.borrow(),b.borrow(),body,max).unwrap(),d);
        }
        let (c,b,p)=(&self.command,&self.before,self.prep.as_mut().unwrap());
        let step=turn(grant(d),w,|effect,reply,recover|p.decide_reply(c.borrow(),b.borrow(),body,max,effect,reply,recover));
        assert!(step.progress().fits(grant(d)));
        assert_eq!(step.progress().copied_bytes,d.copy_bytes);
        step
    }
    fn turn_cap(&self)->usize{512+16*(self.size/self.body.max(1))}
    fn repeat_cap(&self)->usize{64+self.size/self.body.max(1)}
    fn decide(&mut self)->usize{
        let (cap,repeat)=(self.turn_cap(),self.repeat_cap());
        let (mut last,mut same)=(String::new(),0usize);
        for turns in 1..=cap{
            if matches!(self.decide_once(),RetainedCloneStep::Complete(_)){return turns}
            let state=self.prep().turn_state();
            if state==last{same+=1}else{last=state;same=0}
            assert!(same<=repeat,"decision made no progress for {same} turns at turn {turns}: {last}");
        }
        panic!("decision exceeded {cap} turns for {} bytes at body {}: {last}",self.size,self.body)
    }
    fn invert_once(&mut self,diff:&FixtureSource<Puzzle2dDiff>)->RetainedCloneStep{
        let max=self.max;let body=self.body;
        let d=self.prep.as_ref().unwrap().inverse_demand(self.command.borrow(),self.before.borrow(),diff.borrow(),body,max).unwrap();
        let w=self.prep.as_ref().unwrap().inverse_work_demand(self.command.borrow(),self.before.borrow(),diff.borrow(),body,max).unwrap();
        assert!(w>0&&w<=max);
        for g in denied(d){
            let (c,b,p)=(&self.command,&self.before,self.prep.as_mut().unwrap());
            assert_eq!(turn(g,w,|effect,reply,recover|p.inverse_reply(c.borrow(),b.borrow(),diff.borrow(),body,max,effect,reply,recover)).progress(),Default::default());
        }
        let (c,b,p)=(&self.command,&self.before,self.prep.as_mut().unwrap());
        let step=turn(grant(d),w,|effect,reply,recover|p.inverse_reply(c.borrow(),b.borrow(),diff.borrow(),body,max,effect,reply,recover));
        assert!(step.progress().fits(grant(d)));
        assert_eq!(step.progress().copied_bytes,d.copy_bytes);
        step
    }
    fn invert(&mut self,diff:&FixtureSource<Puzzle2dDiff>)->usize{
        let (cap,repeat)=(self.turn_cap(),self.repeat_cap());
        let (mut last,mut same)=(String::new(),0usize);
        for turns in 1..=cap{
            if matches!(self.invert_once(diff),RetainedCloneStep::Complete(_)){return turns}
            let state=self.prep().turn_state();
            if state==last{same+=1}else{last=state;same=0}
            assert!(same<=repeat,"inverse made no progress for {same} turns at turn {turns}: {last}");
        }
        panic!("inverse exceeded {cap} turns for {} bytes at body {}: {last}",self.size,self.body)
    }
    fn close(&mut self){
        let body=self.body;let factory=factory();
        let context=RetainedMutationCloseContext{mutations:&factory};
        let mut prep=self.prep.take().unwrap();
        prep.begin_close();
        for _ in 0..4096{
            if prep.terminal_is_empty(){break}
            let d=prep.close_demand(context,body).unwrap();
            let w=prep.close_work_demand(context,body).unwrap();
            for g in denied(d){
                assert_eq!(turn(g,w.max(1),|effect,reply,recover|prep.close_reply(context,None,body,effect,reply,recover)).progress(),Default::default());
            }
            let step=turn(grant(d),w.max(1),|effect,reply,recover|prep.close_reply(context,None,body,effect,reply,recover));
            assert!(step.progress().fits(grant(d)));
        }
        assert!(prep.terminal_is_empty());
        while !self.before.terminal_is_empty(){self.before.close_once().unwrap();}
        while !self.command.terminal_is_empty(){self.command.close_once().unwrap();}
    }
}

fn mutation(case:&serde_json::Value)->Puzzle2dMutation{serde_json::from_value(case["mutation"].clone()).unwrap()}
fn cases()->Vec<serde_json::Value>{corpus()["cases"].as_array().unwrap().clone()}

fn post_matches(post:&serde_json::Value,expected:&serde_json::Value){
    let nodes=serde_json::to_value(post).unwrap();
    for (id,fields) in expected.as_object().unwrap(){
        let node=nodes["nodes"].as_array().unwrap().iter().find(|n|n["id"]==*id).unwrap();
        for (key,value) in fields.as_object().unwrap(){assert_eq!(node[key],*value,"{id}.{key}")}
    }
}

#[test]
fn every_frozen_case_matches_the_cold_decision_and_inverse_with_exact_quotes() {
    for case in cases(){
        let id=case["id"].as_str().unwrap();
        let m=mutation(&case);
        let cold=<Puzzle2dMutation as ColdMutation<Puzzle2dSnapshot>>::diff(&m,&base());
        let mut run=Run::new(&m,UNITS);
        run.decide();
        let decision=run.prep().take_decision();
        match (case["verdict"].as_str().unwrap(),decision){
            ("admitted",RetainedMutationDecision::Admitted(diff,messages))=>{
                assert_eq!(&diff,cold.diff(),"{id}: funded diff equals the cold diff");
                assert_eq!(messages.len() as u64,case["messages"].as_u64().unwrap(),"{id}: messages");
                let post=protocol::apply_diff_cold(&diff,&base()).unwrap();
                post_matches(&serde_json::to_value(&post).unwrap(),&case["post"]);
                let source=FixtureSource::from_owner(diff);
                run.invert(&source);
                let rows=run.prep().take_inverse();
                assert_eq!(serde_json::to_value(&rows).unwrap(),case["inverse"],"{id}: frozen inverse rows");
                assert_eq!(rows,<Puzzle2dMutation as ColdMutation<Puzzle2dSnapshot>>::inverse(&m,&base()).unwrap(),"{id}: cold inverse rows");
                drain(rows);
                let mut source=source;
                while !source.terminal_is_empty(){source.close_once().unwrap();}
            },
            ("refused",RetainedMutationDecision::Refused(messages))=>assert_eq!(messages.len() as u64,case["messages"].as_u64().unwrap(),"{id}: refusal messages"),
            _=>panic!("{id}: funded verdict differs from the frozen verdict"),
        }
        run.close();
    }
}

#[test]
fn halving_the_work_budget_changes_neither_the_turns_nor_the_outcome() {
    for case in cases(){
        let m=mutation(&case);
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
}

#[test]
fn cancelling_after_any_decision_or_inverse_turn_closes_to_empty() {
    for case in cases(){
        let m=mutation(&case);
        let turns={let mut run=Run::new(&m,UNITS);let t=run.decide();if let RetainedMutationDecision::Admitted(d,_)=run.prep().take_decision(){drain(d)}run.close();t};
        for cut in 0..=turns{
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
            for cut in 0..=inverse_turns{
                let mut run=Run::new(&m,UNITS);run.decide();
                let cold=<Puzzle2dMutation as ColdMutation<Puzzle2dSnapshot>>::diff(&m,&base());
                let source=FixtureSource::from_owner(cold.diff().clone());
                for _ in 0..cut{run.invert_once(&source);}
                let mut source=source;while !source.terminal_is_empty(){source.close_once().unwrap();}
                run.close();
            }
        }
    }
}

#[test]
fn every_body_size_finishes_within_a_bound_by_the_text_length() {
    for body in [1usize,2,64,4096]{
        for case in cases(){
            let m=mutation(&case);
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
}

#[path="🔬️strict/🦀️.rs"]
mod strict;

fn kebab(tag:&str)->String{
    let mut out=String::new();
    for c in tag.chars(){if c.is_ascii_uppercase(){out.push('-');out.push(c.to_ascii_lowercase())}else{out.push(c)}}
    out
}
