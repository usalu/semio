//! 🪁️ The Rust evaluator and the Rust port of the backfill horizon decide the shared vectors like the independent Python oracle and like the TypeScript evaluator.
//! @see ./🐍️.py
//! @see ./🧫️fixtures/🔣️.json
//! @see ../../🪂️horizon/🦀️.rs
use super::horizon::{admits,Facts,Running};
use super::{evaluate,with_unmanaged};
use serde_json::{json,Value};
use std::process::Command;

const NOW:f64=1_000_000_000.;

fn oracle()->Value{
    let script=format!("{}/../../../🧪️tests/🪁️backfill-horizon/🐍️.py",env!("CARGO_MANIFEST_DIR"));
    let done=Command::new("python3").args(["-I",&script]).output().expect("python3");
    assert!(done.status.success(),"{}",String::from_utf8_lossy(&done.stderr));
    serde_json::from_slice(&done.stdout).unwrap()
}

fn shipped()->Value{
    let build:Value=serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy=build["hostCapacity"].clone();
    policy.as_object_mut().unwrap().remove("lightLane");
    for name in ["farHeadBasisPoints","farHeadMilliseconds"]{policy["wait"].as_object_mut().unwrap().remove(name);}
    policy
}

fn play(fixture:&Value,row:&Value)->(Vec<usize>,bool){
    let mut policy=shipped();
    let wait=policy["wait"].as_object_mut().unwrap();
    if row["withoutHorizon"]==true{wait.remove("backfill");}
    else if let Some(maximum)=row.get("backfillMaximumBasisPoints"){wait.get_mut("backfill").unwrap()["maximumBasisPoints"]=maximum.clone();}
    let released=row.get("released").and_then(Value::as_u64).map(|at|at as usize);
    let grants:Vec<&Value>=fixture["grants"].as_array().unwrap().iter().enumerate().filter(|(at,_)|Some(*at)!=released).map(|(_,grant)|grant).collect();
    let available=fixture["availableMegabytes"].as_f64().unwrap()+released.map_or(0.,|at|fixture["grants"][at]["observed"].as_f64().unwrap());
    let ledger:Vec<Value>=grants.iter().enumerate().map(|(at,grant)|json!({"id":format!("grant{at}xxxxxxxx"),"operation":"build","jobs":1,"cpu":1,"reservedMegabytes":grant["reserved"],"admittedAtMs":NOW-grant["ageSeconds"].as_f64().unwrap()*1000.,"observedMegabytes":grant["observed"],"pid":1,"startMs":1,"bootAtMs":0,"durationMilliseconds":grant["durationSeconds"].as_f64().unwrap()*1000.})).collect();
    let host=with_unmanaged(&json!({"version":1,"atMs":NOW,"platform":"darwin","cores":10,"totalMegabytes":fixture["totalMegabytes"],"availableMegabytes":available,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":0,"openFiles":1000,"openFilesMaximum":245760,"attachedImages":null}),&ledger);
    let arrived=NOW-row["headWaitedSeconds"].as_f64().unwrap()*1000.;
    let stream=row["stream"].as_array().unwrap();
    let mut waiters=vec![json!({"request":{"id":"head","operation":"build","priority":"batch","minimumJobs":1,"preferredJobs":1,"fixedMegabytes":fixture["headMegabytes"],"perJobMegabytes":0,"cpuPerJob":1},"arrivedAtMs":arrived,"pid":1,"startMs":1})];
    for (at,each) in stream.iter().enumerate(){
        let mut request=json!({"id":format!("later{at}xxxxxx"),"operation":"test-file","priority":"batch","minimumJobs":1,"preferredJobs":1,"fixedMegabytes":each["megabytes"],"perJobMegabytes":0,"cpuPerJob":1});
        if let Some(seconds)=each.get("durationSeconds"){request["durationMilliseconds"]=json!(seconds.as_f64().unwrap()*1000.);}
        waiters.push(json!({"request":request,"arrivedAtMs":arrived+at as f64+1.,"pid":1,"startMs":1}));
    }
    let evaluation=evaluate(&policy,&host,&ledger,&waiters,NOW,&||false).expect("evaluation");
    let admitted:Vec<&str>=evaluation["decisions"].as_array().unwrap().iter().filter(|row|row["verdict"]=="admit").map(|row|row["id"].as_str().unwrap()).collect();
    ((0..stream.len()).filter(|at|admitted.contains(&format!("later{at}xxxxxx").as_str())).collect(),admitted.contains(&"head"))
}

#[test]
fn the_rust_horizon_and_evaluator_equal_the_oracle_on_the_shared_vectors(){
    let fixture:Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let expected=oracle();
    let rule=shipped()["wait"]["backfill"].clone();
    let strict={let mut bare=rule.clone();for key in ["assumedDurationMilliseconds","unlearnedElapsedBasisPoints","coldDelayMilliseconds"]{bare.as_object_mut().unwrap().remove(key);}bare};
    for (row,want) in fixture["unit"].as_array().unwrap().iter().zip(expected["unit"].as_array().unwrap()){
        let facts=&row["facts"];
        let running:Vec<Running>=facts["running"].as_array().unwrap().iter().map(|grant|Running{megabytes:grant["megabytes"].as_f64().unwrap(),age:grant["ageMilliseconds"].as_f64().unwrap(),duration:grant["durationMilliseconds"].as_f64()}).collect();
        let got=admits(if row["withoutCold"].as_bool()==Some(true){&strict}else{&rule},&Facts{need:facts["needMegabytes"].as_f64().unwrap(),spare:facts["spareMegabytes"].as_f64().unwrap(),drained:facts["drainedMegabytes"].as_f64().unwrap(),backfilled:facts["backfilledMegabytes"].as_f64().unwrap(),candidate:facts["candidateMegabytes"].as_f64().unwrap(),duration:facts["candidateDurationMilliseconds"].as_f64(),prior:facts["candidatePriorMilliseconds"].as_f64(),cold_ahead:facts["coldAhead"].as_f64().unwrap_or(0.),running:&running});
        assert_eq!(got,want["admit"].as_bool().unwrap(),"{}",row["name"]);
    }
    for (row,want) in fixture["scenarios"].as_array().unwrap().iter().zip(expected["scenarios"].as_array().unwrap()){
        let (ahead,head)=play(&fixture,row);
        let wanted:Vec<usize>=want["ahead"].as_array().unwrap().iter().map(|at|at.as_u64().unwrap() as usize).collect();
        assert_eq!(ahead,wanted,"{}",row["name"]);
        assert_eq!(head,want["head"].as_bool().unwrap(),"{}",row["name"]);
    }
}
