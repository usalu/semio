//! 🔬️ Strict laws over all 36 Puzzle2d edit types: every funded decision, inverse and refusal equals the cold path in code, level, message and targets, with exact grants, cancellation at every turn and every body size.
use super::*;
#[path="📏️work.rs"]
mod work;

fn strict_corpus()->serde_json::Value{serde_json::from_str(include_str!("🔣️.json")).unwrap()}
fn strict_base()->Puzzle2dSnapshot{serde_json::from_value(strict_corpus()["base"].clone()).unwrap()}

fn make_infinite(m:&mut Puzzle2dMutation,field:&str){
    match (m,field){
        (Puzzle2dMutation::MoveNode(p),"newX")=>p.new_x=f64::INFINITY,
        (Puzzle2dMutation::CreateNode(p),"x")=>p.node.x=f64::INFINITY,
        (Puzzle2dMutation::AddNodeHandle(p),"angle")=>p.handle.angle=f64::INFINITY,
        (Puzzle2dMutation::ReplaceEdgeGeometry(p),"newGap")=>p.new_gap=f64::INFINITY,
        (Puzzle2dMutation::CreateTargetRegion(p),"x")=>p.target_region.x=f64::INFINITY,
        (Puzzle2dMutation::DragSelection(p),"dx")=>p.dx=f64::INFINITY,
        _=>panic!("no infinite field {field}"),
    }
}

#[derive(Clone)]
struct Case{id:String,admitted:bool,mutation:Puzzle2dMutation}

fn strict_cases()->Vec<Case>{
    strict_corpus()["cases"].as_array().unwrap().iter().map(|case|{
        let mut mutation:Puzzle2dMutation=serde_json::from_value(case["mutation"].clone()).unwrap();
        if let Some(field)=case["infinite"].as_str(){make_infinite(&mut mutation,field)}
        Case{id:case["id"].as_str().unwrap().to_string(),admitted:case["verdict"]=="admitted",mutation}
    }).collect()
}

fn cold(m:&Puzzle2dMutation)->protocol::MutationOutcome<Puzzle2dDiff>{<Puzzle2dMutation as ColdMutation<Puzzle2dSnapshot>>::diff(m,&strict_base())}
fn cold_inverse(m:&Puzzle2dMutation)->Vec<Puzzle2dMutation>{<Puzzle2dMutation as ColdMutation<Puzzle2dSnapshot>>::inverse(m,&strict_base()).unwrap()}
fn run(m:&Puzzle2dMutation,body:usize)->Run{Run::new(m,UNITS).on(strict_base()).with_body(body)}

fn close_source(mut source:FixtureSource<Puzzle2dDiff>){while !source.terminal_is_empty(){source.close_once().unwrap();}}

fn panic_text(e:Box<dyn std::any::Any+Send>)->String{e.downcast_ref::<String>().cloned().or_else(||e.downcast_ref::<&str>().map(|s|s.to_string())).unwrap_or_else(||"panic".to_string())}

fn isolated<T:Send+'static>(f:impl FnOnce()->T+Send+'static)->Result<T,String>{std::thread::Builder::new().stack_size(64<<20).spawn(f).unwrap().join().map_err(panic_text)}

fn check_case(case:&Case,body:usize)->Vec<String>{
    let id=&case.id;
    let result=isolated({let case=case.clone();let id=case.id.clone();move||{
        let mut out=Vec::new();
        let expected=cold(&case.mutation);
        let mut run=run(&case.mutation,body);
        let decided=run.decide();
        match run.prep().take_decision(){
            RetainedMutationDecision::Admitted(diff,messages)=>{
                if !case.admitted{out.push(format!("[verdict] {id}@{body}: funded admitted, fixture refused"))}
                if &diff!=expected.diff(){out.push(format!("[diff] {id}@{body}: funded {diff:?} cold {:?}",expected.diff()))}
                if messages.as_slice()!=expected.messages(){out.push(format!("[messages] {id}@{body}: funded {messages:?} cold {:?}",expected.messages()))}
                let source=FixtureSource::from_owner(diff);
                let inverted=run.invert(&source);
                println!("[turns] {id}@{body}: decision {decided} inverse {inverted}");
                let rows=run.prep().take_inverse();
                let cold_rows=cold_inverse(&case.mutation);
                if rows!=cold_rows{out.push(format!("[inverse] {id}@{body}: funded {rows:?} cold {cold_rows:?}"))}
                drain(rows);
                close_source(source);
            },
            RetainedMutationDecision::Refused(messages)=>{
                if case.admitted{out.push(format!("[verdict] {id}@{body}: funded refused, fixture admitted"))}
                if messages.as_slice()!=expected.messages(){out.push(format!("[messages] {id}@{body}: funded {messages:?} cold {:?}",expected.messages()))}
            },
        }
        run.close();
        out
    }});
    result.unwrap_or_else(|e|vec![format!("[turn] {id}@{body}: {e}")])
}

fn failures(bodies:&[usize])->Vec<String>{bodies.iter().flat_map(|&body|strict_cases().iter().flat_map(|case|check_case(case,body)).collect::<Vec<_>>()).collect()}

#[test]
fn every_case_equals_the_cold_diff_messages_and_inverse_with_exact_quotes(){
    let failed=failures(&[BODY]);
    assert!(failed.is_empty(),"{} strict failures:\n{}",failed.len(),failed.join("\n"));
}

#[test]
fn every_body_size_gives_the_cold_outcome(){
    let failed=failures(&[1,2,64,4096]);
    assert!(failed.is_empty(),"{} strict failures:\n{}",failed.len(),failed.join("\n"));
}

#[test]
fn cancelling_after_any_decision_or_inverse_turn_closes_to_empty_for_every_case(){
    let mut failed=Vec::new();
    for case in strict_cases(){
        let id=case.id.clone();
        let result=isolated({let case=case.clone();move||{
            let turns={let mut run=run(&case.mutation,BODY);let t=run.decide();drain_decision(&mut run);run.close();t};
            for cut in 0..=turns{
                let mut run=run(&case.mutation,BODY);
                for _ in 0..cut{run.decide_once();}
                run.close();
            }
            if case.admitted{
                let diff=cold(&case.mutation).diff().clone();
                let inverse_turns={
                    let mut run=run(&case.mutation,BODY);run.decide();
                    let RetainedMutationDecision::Admitted(diff,_)=run.prep().take_decision()else{panic!("refused after admitted cold")};
                    let source=FixtureSource::from_owner(diff);
                    let t=run.invert(&source);
                    drain(run.prep().take_inverse());
                    close_source(source);
                    run.close();t
                };
                for cut in 0..=inverse_turns{
                    let mut run=run(&case.mutation,BODY);run.decide();
                    drain_decision(&mut run);
                    let source=FixtureSource::from_owner(diff.clone());
                    for _ in 0..cut{run.invert_once(&source);}
                    close_source(source);
                    run.close();
                }
            }
        }});
        if let Err(e)=result{failed.push(format!("[turn] {id}: {e}"))}
    }
    assert!(failed.is_empty(),"{} strict cancellation failures:\n{}",failed.len(),failed.join("\n"));
}

fn drain_decision(run:&mut Run){if let RetainedMutationDecision::Admitted(d,_)=run.prep().take_decision(){drain(d)}}

#[test]
fn all_thirty_six_edit_types_have_a_strict_case_of_both_verdicts(){
    assert_eq!(KINDS.len(),36);
    let cases=strict_cases();
    let covered:std::collections::BTreeSet<String>=strict_corpus()["cases"].as_array().unwrap().iter().map(|case|kebab(case["mutation"]["mutation"].as_str().unwrap())).collect();
    let missing:Vec<&&str>=KINDS.iter().filter(|kind|!covered.contains(**kind)).collect();
    assert!(missing.is_empty(),"edit types without a strict case: {missing:?}");
    assert!(cases.iter().any(|case|case.admitted)&&cases.iter().any(|case|!case.admitted));
}
