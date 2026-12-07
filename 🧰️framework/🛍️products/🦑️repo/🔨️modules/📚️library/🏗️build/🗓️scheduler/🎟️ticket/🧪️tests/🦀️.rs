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


#[test]
fn an_undecided_owner_retries_its_exact_request_once_without_a_group() {
    use crate::{run_merged,Ledger,MergedWorkDone,Notice,TicketPorts};
    use std::sync::Mutex;

    struct Runner { calls:Mutex<Vec<(String,bool)>> }
    impl Ledger for Runner {
        fn transact(&self,action:Action<'_>,check:&dyn Fn()->io::Result<()>)->io::Result<Reply> {
            check()?;
            Ok(match action {
                Action::Submit(request)=>{
                    let id=request.id();
                    self.calls.lock().unwrap().push((id.into(),request.0.get("merge").is_some()));
                    Reply::Submitted {ticket:Ticket {id:id.into(),job_id:id.into(),generation:None},attached:false,merged:false}
                }
                Action::Observe(ticket,_)=>Reply::Observed(Position::Running {generation:1,reserve_megabytes:32,runner:true,stopping:false,
                    progress:None,parts:if ticket.id()=="owner" {vec![("owner".into(),"part-a".into())]}else{Vec::new()}}),
                Action::CompleteParts(ticket,_,parts)=>{
                    assert_eq!(ticket.id(),"owner");
                    assert_eq!(parts.get("owner"),Some(&PartExit::Split));
                    Reply::Committed(true)
                }
                Action::Complete(ticket,_)=>{
                    assert_eq!(ticket.id(),"owner~split");
                    Reply::Committed(true)
                }
                Action::Cancel(_)=>panic!("unexpected cancellation"),
            })
        }
    }

    let vector:Value=serde_json::from_str(include_str!("merge.json")).unwrap();
    let mut request=vector["base"].clone();
    request["id"]="owner".into();
    request["key"]="selection-a".into();
    request["estimate"]=json!({"class":"test","floorMegabytes":32,"limitMegabytes":32});
    request["merge"]=json!({"group":"cargo","part":"part-a"});
    let request=TicketRequest::parse(&request.to_string()).unwrap();
    let ledger=Runner {calls:Mutex::new(Vec::new())};
    let notices=Mutex::new(Vec::new());
    let ports=TicketPorts {cancelled:&||false,notice:&|notice|if let Notice::Writer {key,..}=notice {notices.lock().unwrap().push(key)}};
    let outcome=run_merged(&ledger,request,ports,|context|{
        let parts=if context.parts.is_empty(){BTreeMap::new()}else{BTreeMap::from([(context.ticket_id.into(),PartExit::Split)])};
        Ok(MergedWorkDone {completion:Completion::from_exit(Exit::Ok),value:context.ticket_id.to_owned(),parts})
    }).unwrap();
    let calls=ledger.calls.into_inner().unwrap();
    assert_eq!(serde_json::to_value(calls.iter().map(|(id,_)|id).collect::<Vec<_>>()).unwrap(),vector["splitRetry"]);
    assert_eq!(calls.iter().map(|(_,group)|*group).collect::<Vec<_>>(),[true,false]);
    assert_eq!(outcome.ticket_id,"owner~split");
    assert_eq!(outcome.value.as_deref(),Some("owner~split"));
    assert_eq!(outcome.exit,Exit::Ok);
    assert_eq!(notices.into_inner().unwrap(),["split"]);
}
