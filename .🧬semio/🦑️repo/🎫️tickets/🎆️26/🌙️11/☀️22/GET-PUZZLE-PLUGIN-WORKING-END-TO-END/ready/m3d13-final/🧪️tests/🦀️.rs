//! 🧪️ Funded retained Puzzle3d mutations: every frozen case matches the cold path, every turn is exact against the heap observer, and every cancellation closes to empty.
use protocol::{ColdMutation,RetainedDone as Done,RetainedReply as Reply,RetainedMutationCloseContext,RetainedMutationDecision,RetainedMutationPreparation};
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneStep};
use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory,OriginalRetirementFailure,RetainedAllocationEffect,RetirementDemand,ValueError};
use semio_framework_value_clone_source_testing::{FixtureSource,drive::{drive,drive_reply}};
use semio_os_kernel as protocol;
use semio_s_artifact_puzzle_3d_mutations::{Puzzle3dMutation,Puzzle3dMutationPreparation,Puzzle3dSnapshot,KINDS};
use semio_s_artifact_puzzle_3d_diff::Puzzle3dDiff;
use std::sync::Arc;

const BODY:usize=4096;
const UNITS:u64=1<<20;
type Preparation=Puzzle3dMutationPreparation;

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
fn base()->Puzzle3dSnapshot{serde_json::from_value(corpus()["base"].clone()).unwrap()}
fn factory()->Arc<dyn ArtifactOwnedValueRetirementFactory<Puzzle3dMutation>>{Arc::new(protocol::os_store::document_store_owners::BoundedArtifactRetirementFactory::new())}

struct Run{before:FixtureSource<Puzzle3dSnapshot>,command:FixtureSource<Puzzle3dMutation>,prep:Option<Preparation>,max:u64,body:usize}
impl Run{
    fn new(mutation:&Puzzle3dMutation,max:u64)->Self{Self::on(base(),mutation,max)}
    fn on(snapshot:Puzzle3dSnapshot,mutation:&Puzzle3dMutation,max:u64)->Self{Self{before:FixtureSource::from_owner(snapshot),command:FixtureSource::from_owner(mutation.clone()),prep:Some(Preparation::new()),max,body:BODY}}
    fn with_body(mut self,body:usize)->Self{self.body=body;self}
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
    fn turn_cap(&self)->usize{
        let before=self.before.borrow();let before=before.get();
        256*(1+before.objects.len()+before.attractions.len()+before.target_volumes.len()+before.references.len()+before.objects.iter().map(|o|o.vortices.len()).sum::<usize>())
    }
    fn decide(&mut self)->usize{
        let cap=self.turn_cap();
        let mut idle=0;
        for turns in 1..=cap{
            let step=self.decide_once();
            if matches!(step,RetainedCloneStep::Complete(_)){return turns}
            idle=if step.progress()==Default::default(){idle+1}else{0};
            assert!(idle<2,"decision stalled: two quoted turns in a row made no progress");
        }
        panic!("decision exceeded its derived turn bound of {cap}")
    }
    fn invert_once(&mut self,diff:&FixtureSource<Puzzle3dDiff>)->RetainedCloneStep{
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
    fn invert(&mut self,diff:&FixtureSource<Puzzle3dDiff>)->usize{
        for turns in 1..256{if matches!(self.invert_once(diff),RetainedCloneStep::Complete(_)){return turns}}
        panic!("inverse stalled")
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

fn typed(row:&serde_json::Value)->Puzzle3dMutation{
    let mut fields=row.as_object().unwrap().clone();
    let tag=fields.remove("mutation").unwrap();
    let tag=tag.as_str().unwrap();
    let name:String=tag[..1].to_uppercase().chars().chain(tag[1..].chars()).collect();
    serde_json::from_value(serde_json::json!({name:fields})).unwrap()
}
fn typed_checked(row:&serde_json::Value)->Result<Puzzle3dMutation,String>{
    let mut fields=row.as_object().ok_or("row is not an object")?.clone();
    let tag=fields.remove("mutation").ok_or("row has no tag")?;
    let tag=tag.as_str().ok_or("tag is not text")?;
    let name:String=tag[..1].to_uppercase().chars().chain(tag[1..].chars()).collect();
    serde_json::from_value(serde_json::json!({name:fields})).map_err(|e|e.to_string())
}
#[test]
fn every_fixture_row_decodes(){
    let mut errors=Vec::new();
    if let Err(e)=serde_json::from_value::<Puzzle3dSnapshot>(corpus()["base"].clone()){errors.push(format!("base: {e}"))}
    for case in cases(){
        let id=case["id"].as_str().unwrap_or("?").to_string();
        if let Err(e)=typed_checked(&case["mutation"]){errors.push(format!("{id} mutation: {e}"))}
        for (i,row) in case["inverse"].as_array().into_iter().flatten().enumerate(){if let Err(e)=typed_checked(row){errors.push(format!("{id} inverse {i}: {e}"))}}
    }
    assert!(errors.is_empty(),"undecodable fixture rows:\n{}",errors.join("\n"));
}
fn mutation(case:&serde_json::Value)->Puzzle3dMutation{typed(&case["mutation"])}
fn cases()->Vec<serde_json::Value>{corpus()["cases"].as_array().unwrap().clone()}

fn post_matches(post:&serde_json::Value,expected:&serde_json::Value){
    for (collection,rows) in expected.as_object().unwrap(){
        for (id,fields) in rows.as_object().unwrap(){
            let row=post[collection].as_array().unwrap().iter().find(|n|n["id"]==*id);
            if fields.is_null(){assert!(row.is_none(),"{id} is gone");continue}
            let row=row.unwrap();
            for (key,value) in fields.as_object().unwrap(){assert_eq!(row[key],*value,"{id}.{key}")}
        }
    }
}

#[test]
fn every_frozen_case_matches_the_cold_decision_and_inverse_with_exact_quotes() {
    for case in cases(){
        let id=case["id"].as_str().unwrap();
        let m=mutation(&case);
        let cold=<Puzzle3dMutation as ColdMutation<Puzzle3dSnapshot>>::diff(&m,&base());
        let mut run=Run::new(&m,UNITS);
        run.decide();
        let decision=run.prep().take_decision();
        match (case["verdict"].as_str().unwrap(),decision){
            ("admitted",RetainedMutationDecision::Admitted(diff,messages))=>{
                assert_eq!(&diff,cold.diff(),"{id}: funded diff equals the cold diff");
                assert_eq!(messages.len() as u64,case["messages"].as_u64().unwrap(),"{id}: message count");
                assert_eq!(messages.as_slice(),&cold.messages()[..],"{id}: funded messages equal the cold messages");
                let post=protocol::apply_diff_cold(&diff,&base()).unwrap();
                let post=serde_json::to_value(&post).unwrap();
                if let Some(expected)=case.get("post"){post_matches(&post,expected)}
                for (pointer,value) in case.get("root").and_then(|r|r.as_object()).into_iter().flatten(){assert_eq!(post.pointer(pointer),Some(value),"{id}: {pointer}")}
                let source=FixtureSource::from_owner(diff);
                run.invert(&source);
                let rows=run.prep().take_inverse();
                if let Some(frozen)=case.get("inverse"){assert_eq!(rows,frozen.as_array().unwrap().iter().map(typed).collect::<Vec<_>>(),"{id}: frozen inverse rows")}
                assert_eq!(rows,<Puzzle3dMutation as ColdMutation<Puzzle3dSnapshot>>::inverse(&m,&base()).unwrap(),"{id}: cold inverse rows");
                drain(rows);
                let mut source=source;
                while !source.terminal_is_empty(){source.close_once().unwrap();}
            },
            ("refused",RetainedMutationDecision::Refused(messages))=>{
                assert_eq!(messages.len() as u64,case["messages"].as_u64().unwrap(),"{id}: refusal message count");
                assert_eq!(messages.as_slice(),&cold.messages()[..],"{id}: funded refusal equals the cold messages");
            },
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
                let cold=<Puzzle3dMutation as ColdMutation<Puzzle3dSnapshot>>::diff(&m,&base());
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
    for body in [1usize,2,64,4095,4096,4097]{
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

fn kebab(tag:&str)->String{
    let mut out=String::new();
    for c in tag.chars(){if c.is_ascii_uppercase(){out.push('-');out.push(c.to_ascii_lowercase())}else{out.push(c)}}
    out
}

#[test]
fn every_catalogue_kind_has_a_funded_leaf_and_a_frozen_case() {
    let covered:std::collections::BTreeSet<String>=cases().iter().map(|case|kebab(case["mutation"]["mutation"].as_str().unwrap())).collect();
    let missing:Vec<&&str>=KINDS.iter().filter(|kind|!covered.contains(**kind)).collect();
    assert!(missing.is_empty(),"catalogue kinds without a funded leaf and frozen case: {missing:?}");
    for case in cases(){
        let m=mutation(&case);
        let run=Run::new(&m,UNITS);
        let demand=run.prep.as_ref().unwrap().decision_demand(run.command.borrow(),run.before.borrow(),BODY,UNITS);
        assert!(demand.is_ok(),"{}: {:?}",case["id"],demand.err());
        let mut run=run;run.decide();
        if let RetainedMutationDecision::Admitted(d,_)=run.prep().take_decision(){drain(d)}
        run.close();
    }
}

fn crowded(extra:usize)->Puzzle3dSnapshot{
    let mut base=corpus()["base"].clone();
    for at in 0..extra{base["objects"].as_array_mut().unwrap().push(serde_json::json!({"id":format!("x{at}"),"origin":[at as f64,0.0,0.0],"vortices":[{"id":"q","position":[0.0,0.0,0.0]}]}))}
    serde_json::from_value(base).unwrap()
}

#[test]
fn selection_work_per_turn_does_not_depend_on_the_number_of_objects() {
    let m=typed(&serde_json::json!({"mutation":"dragSelection","targets":["p1"],"offset":[1.0,0.0,0.0]}));
    let mut quotes=Vec::new();
    for extra in [2usize,200]{
        let mut run=Run::on(crowded(extra),&m,UNITS);
        let (mut turns,mut work,mut copy,mut depth)=(0usize,0u64,0usize,0usize);
        loop{
            let (c,b,p)=(&run.command,&run.before,run.prep.as_mut().unwrap());
            let d=p.decision_demand(c.borrow(),b.borrow(),BODY,UNITS).unwrap();
            let w=p.decision_work_demand(c.borrow(),b.borrow(),BODY,UNITS).unwrap();
            assert!(w>0);
            let step=turn(grant(d),w,|effect,reply,recover|p.decide_reply(c.borrow(),b.borrow(),BODY,UNITS,effect,reply,recover));
            assert!(step.progress().fits(grant(d)));
            turns+=1;work=work.max(w);copy=copy.max(d.copy_bytes);depth=depth.max(d.depth);
            if matches!(step,RetainedCloneStep::Complete(_)){break}
            assert!(turns<100_000,"selection stalled");
        }
        if let RetainedMutationDecision::Admitted(diff,_)=run.prep().take_decision(){drain(diff)}
        run.close();
        quotes.push((turns,work,copy,depth));
    }
    assert!(quotes[1].0>quotes[0].0,"more objects take more turns: {quotes:?}");
    assert_eq!((quotes[0].1,quotes[0].2,quotes[0].3),(quotes[1].1,quotes[1].2,quotes[1].3),"the quote of one turn is the same for 2 and 200 objects: {quotes:?}");
}

fn scaled_scene(factor:usize)->(Puzzle3dSnapshot,Puzzle3dMutation){
    let (objects,targets)=(20*factor,10*factor);
    let mut base=corpus()["base"].clone();
    for at in 0..objects{base["objects"].as_array_mut().unwrap().push(serde_json::json!({"id":format!("x{at}"),"origin":[at as f64,0.0,0.0],"vortices":[{"id":"q","position":[0.0,0.0,0.0]}]}))}
    let ids:Vec<String>=(0..targets).map(|at|format!("x{}",(at*7919)%objects)).collect::<std::collections::BTreeSet<_>>().into_iter().rev().collect();
    (serde_json::from_value(base).unwrap(),typed(&serde_json::json!({"mutation":"dragSelection","targets":ids,"offset":[1.0,0.0,0.0]})))
}

#[test]
fn selection_total_turns_grow_at_most_two_and_a_half_times_per_doubling() {
    let mut turns=Vec::new();
    for factor in [10usize,20,40]{
        let (snapshot,m)=scaled_scene(factor);
        let mut run=Run::on(snapshot,&m,UNITS);
        let mut count=0usize;
        loop{
            let (c,b,p)=(&run.command,&run.before,run.prep.as_mut().unwrap());
            let d=p.decision_demand(c.borrow(),b.borrow(),BODY,UNITS).unwrap();
            let w=p.decision_work_demand(c.borrow(),b.borrow(),BODY,UNITS).unwrap();
            let step=turn(grant(d),w,|effect,reply,recover|p.decide_reply(c.borrow(),b.borrow(),BODY,UNITS,effect,reply,recover));
            count+=1;
            if matches!(step,RetainedCloneStep::Complete(_)){break}
            assert!(count<5_000_000,"selection stalled");
        }
        if let RetainedMutationDecision::Admitted(diff,_)=run.prep().take_decision(){drain(diff)}
        run.close();
        turns.push(count);
    }
    assert!(turns[1] as f64<=2.5*turns[0] as f64&&turns[2] as f64<=2.5*turns[1] as f64,"turns per doubling: {turns:?}");
}

fn colon_scene()->Puzzle3dSnapshot{
    let mut base=corpus()["base"].clone();
    let objects=base["objects"].as_array_mut().unwrap();
    for (id,x,vortex) in [("m1",20.0,"m2:s"),("m2",21.0,"s"),("m3",22.0,"m3:t"),("m4",23.0,"t")]{
        objects.push(serde_json::json!({"id":id,"origin":[x,0.0,0.0],"vortices":[{"id":vortex,"position":[0.0,0.0,0.0]},{"id":"u","position":[0.0,1.0,0.0]}]}));
    }
    let gaps=|id:&str,from:&str,to:&str,gap:f64|serde_json::json!({"id":id,"attracting":from,"attracted":to,"gap":gap,"shift":0.0,"rise":0.0,"rotation":0.0,"turn":0.0,"tilt":0.0,"x":0.0,"y":0.0});
    let attractions=base["attractions"].as_array_mut().unwrap();
    attractions.push(gaps("b1","m3:t","m4:u",0.5));
    attractions.push(gaps("b2","m2:s","m3:u",0.6));
    attractions.push(gaps("b3","m1:m2:s","m4:t",0.7));
    attractions.push(gaps("b4","m4:t","m1:u",0.8));
    serde_json::from_value(base).unwrap()
}

#[test]
fn attraction_ends_that_are_full_vortex_ids_resolve_like_the_cold_path() {
    for targets in [vec!["m1"],vec!["m2"],vec!["m3"],vec!["m4"],vec!["m1","m4"],vec!["m2","m3"]]{
        let m=typed(&serde_json::json!({"mutation":"dragSelection","targets":targets,"offset":[1.0,0.0,0.0]}));
        let snapshot=colon_scene();
        let cold=<Puzzle3dMutation as ColdMutation<Puzzle3dSnapshot>>::diff(&m,&snapshot);
        let mut run=Run::on(snapshot.clone(),&m,UNITS);
        run.decide();
        match run.prep().take_decision(){
            RetainedMutationDecision::Admitted(diff,_)=>{
                assert_eq!(&diff,cold.diff(),"{targets:?}: funded diff equals the cold diff");
                let source=FixtureSource::from_owner(diff);
                run.invert(&source);
                let rows=run.prep().take_inverse();
                assert_eq!(rows,<Puzzle3dMutation as ColdMutation<Puzzle3dSnapshot>>::inverse(&m,&snapshot).unwrap(),"{targets:?}: cold inverse rows");
                drain(rows);
                let mut source=source;
                while !source.terminal_is_empty(){source.close_once().unwrap();}
            },
            RetainedMutationDecision::Refused(_)=>panic!("{targets:?}: refused"),
        }
        run.close();
    }
}

const IDS:[&str;19]=["o1","o2","o8","o9","p1","p2","p3","v1","w1","u1","z1","q","t1","r1","a1","a8","a9","c1","c2"];

fn renamed(value:&serde_json::Value,rename:&dyn Fn(&str)->String)->serde_json::Value{
    use serde_json::Value;
    match value{
        Value::String(text)=>Value::String(text.split(':').map(|part|if IDS.contains(&part){rename(part)}else{part.to_string()}).collect::<Vec<_>>().join(":")),
        Value::Array(rows)=>Value::Array(rows.iter().map(|row|renamed(row,rename)).collect()),
        Value::Object(fields)=>Value::Object(fields.iter().map(|(key,row)|(key.clone(),renamed(row,rename))).collect()),
        other=>other.clone(),
    }
}

fn agrees_with_cold(case:&serde_json::Value,body:usize,rename:&dyn Fn(&str)->String){
    let snapshot:Puzzle3dSnapshot=serde_json::from_value(renamed(&corpus()["base"],rename)).unwrap();
    let m=typed(&renamed(&case["mutation"],rename));
    agrees_on(case["id"].as_str().unwrap(),snapshot,m,body);
}

fn agrees_on(id:&str,snapshot:Puzzle3dSnapshot,m:Puzzle3dMutation,body:usize){
    let cold=<Puzzle3dMutation as ColdMutation<Puzzle3dSnapshot>>::diff(&m,&snapshot);
    let mut run=Run::on(snapshot.clone(),&m,UNITS).with_body(body);
    run.decide();
    match run.prep().take_decision(){
        RetainedMutationDecision::Admitted(diff,messages)=>{
            assert_eq!(&diff,cold.diff(),"{id}: diff");
            assert_eq!(messages.as_slice(),&cold.messages()[..],"{id}: messages");
            let source=FixtureSource::from_owner(diff);
            run.invert(&source);
            let rows=run.prep().take_inverse();
            assert_eq!(rows,<Puzzle3dMutation as ColdMutation<Puzzle3dSnapshot>>::inverse(&m,&snapshot).unwrap(),"{id}: inverse");
            drain(rows);
            let mut source=source;while !source.terminal_is_empty(){source.close_once().unwrap();}
        },
        RetainedMutationDecision::Refused(messages)=>assert_eq!(messages.as_slice(),&cold.messages()[..],"{id}: refusal messages"),
    }
    run.close();
}

fn alone(name:String,work:impl FnOnce()+Send+'static)->Option<String>{
    let joined=std::thread::Builder::new().name(name).stack_size(64<<20).spawn(work).unwrap().join();
    joined.err().map(|payload|payload.downcast_ref::<String>().cloned().or_else(||payload.downcast_ref::<&str>().map(|text|text.to_string())).unwrap_or_default())
}

#[test]
fn quotes_umlauts_colons_and_every_body_size_agree_with_the_cold_path_for_every_case() {
    type Rename=fn(&str)->String;
    let variants:[(&str,Rename,&[usize]);4]=[
        ("plain",|id|id.to_string(),&[1,2,64,4096]),
        ("quote and umlaut",|id|format!("{id}\"\u{fc}"),&[1,4096]),
        ("leading umlaut",|id|format!("\u{e4}{id}"),&[2,64]),
        ("trailing colon part",|id|format!("{id}:c"),&[1,4096]),
    ];
    let mut failures=Vec::new();
    for (label,rename,bodies) in variants{
        for &body in bodies{
            for case in cases(){
                let name=format!("{label}/{body}/{}",case["id"]);
                if let Some(text)=alone(name.clone(),move||agrees_with_cold(&case,body,&rename)){failures.push(format!("{name}: {}",text.lines().next().unwrap_or("")))}
            }
        }
    }
    assert!(failures.is_empty(),"{} cases differ from the cold path:\n{}",failures.len(),failures.join("\n"));
}

#[test]
fn every_leaf_agrees_with_the_cold_path_when_its_ids_are_absent_and_when_it_changes_nothing() {
    let mut failures=Vec::new();
    for case in cases(){
        let (id,row)=(case["id"].as_str().unwrap().to_string(),case["mutation"].clone());
        let gone=row.clone();
        if let Some(text)=alone(format!("absent/{id}"),move||{
            let m=typed(&renamed(&gone,&|id|format!("{id}-gone")));
            agrees_on(&format!("absent/{}",gone["mutation"]),base(),m,64);
        }){failures.push(format!("absent/{id}: {}",text.lines().next().unwrap_or("")))}
        if case["verdict"]=="admitted"{
            let label=id.clone();
            if let Some(text)=alone(format!("again/{id}"),move||{
                let m=typed(&row);
                let cold=<Puzzle3dMutation as ColdMutation<Puzzle3dSnapshot>>::diff(&m,&base());
                let after=protocol::apply_diff_cold(cold.diff(),&base()).unwrap();
                agrees_on(&format!("again/{label}"),after,m,64);
            }){failures.push(format!("again/{id}: {}",text.lines().next().unwrap_or("")))}
        }
    }
    assert!(failures.is_empty(),"{} derived cases differ from the cold path:\n{}",failures.len(),failures.join("\n"));
}
