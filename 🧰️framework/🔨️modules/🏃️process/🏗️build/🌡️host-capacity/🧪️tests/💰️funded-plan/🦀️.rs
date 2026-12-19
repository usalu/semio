use serde_json::{json,Value};

#[test]
fn mandatory_plan_distinguishes_impossible_and_temporarily_unavailable(){
 let fixture:Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
 let request=json!({"id":"mandatory1","operation":"run","priority":"batch","minimumJobs":1,"preferredJobs":1,"fixedMegabytes":1536,"perJobMegabytes":6144,"minimumMegabytes":7680,"cpuPerJob":4,"mandatoryPlan":true,"retainReservation":true});
 let waiter=json!({"request":request,"arrivedAtMs":1000000,"pid":1});
 for (total,available,reason) in [(8192,8192,Some("never")),(16384,5000,None)] {
  let host=json!({"version":1,"atMs":1000000,"platform":"darwin","cores":10,"totalMegabytes":total,"availableMegabytes":available,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":0,"openFiles":0,"openFilesMaximum":100000,"attachedImages":null});
  let result=super::evaluate(&fixture["policy"],&host,&[],&[waiter.clone()],1000000.,&||false).unwrap();
  let decision=&result["decisions"][0];assert_eq!(decision["verdict"],"wait");if let Some(reason)=reason {assert_eq!(decision["reason"],reason);}else{assert_ne!(decision["reason"],"never");}
 }
}

#[test]
fn mandatory_reservation_survives_idle_and_missing_observation(){
 let fixture:Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
 let rows:Vec<Value>=serde_json::from_str(include_str!("retained.json")).unwrap();
 let memory=&fixture["policy"]["memory"];
 for row in rows {
  let grant=json!({"id":"retained1","operation":"run","jobs":1,"cpu":1,"reservedMegabytes":row["reserved"],"mandatoryMegabytes":row["mandatory"],"observedMegabytes":row["observed"],"admittedAtMs":1,"lowSinceMs":1,"childlessSinceMs":1,"retainReservation":true});
  assert!(super::charge::idle(memory,&grant,2000000.).is_none());
  assert!(super::charge::charged(memory,&grant,2000000.)>=row["expectedMinimum"].as_f64().unwrap());
 }
}
