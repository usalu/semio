//! 🧪️ Verifies exact runner ownership before the physical completion event.
use super::*;

#[test]
fn generation_must_own_the_completion() {
    let rows:Vec<Value>=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let process=json!({"pid":42,"start":"started"});
    for case in rows {
        let state=case["state"].as_str().unwrap();
        let ticket=Ticket{id:"ticket".into(),job_id:"job".into(),generation:case["generation"].as_u64()};
        let mut original=json!({"ticketJob":{"ticket":"job"},"finished":[],"jobs":{"job":{
            "id":"job","seq":if state=="replacement"{2}else{1},"status":"running","runner":if state=="watcher"{"peer"}else{"ticket"},
            "stopping":state=="stopping","tickets":{"ticket":{"state":if state=="stopping"{"cancelled"}else{"live"},"process":process}}}}});
        if state=="finished"{original["jobs"]=json!({});}
        let mut events=vec![];
        let reply=Action::Complete(&ticket,&Completion::from_exit(Exit::Ok)).apply(&mut original,&mut events,1,Some(&process),
            &|_,_,_|None,&mut |_,events,event|{events.push(event);Some(())}).unwrap();
        let accepted=case["accepted"]==true;
        assert!(matches!(reply,Reply::Committed(value) if value==accepted),"{}",case["name"]);
        assert_eq!(events.len(),usize::from(accepted));
    }
}
