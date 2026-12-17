#[cfg(test)]
mod route_tests {
 use super::*;
 use semio_framework_job::OriginalRetirementPump;
 use semio_framework_value::{RetainedCloneGrant,RetainedCloneStep,RetainedWorkPoll,retirement::controlled::ControlledRetirement};
 use serde_json::{Value,json};
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:1<<22,maximum_capacity_bytes:1<<22,maximum_release_bytes:1<<22,maximum_depth:128}}
 fn fixture()->DrawingSnapshot{
  let entries:Vec<Value>=serde_json::from_str(include_str!("FIXTURE")).unwrap();
  let mut doc=entries.iter().find(|r|r["name"]=="hidden ancestor retains child").unwrap()["document"].clone();
  let group=doc["layers"][0].clone();let mut node=group["children"][0].clone();
  for i in 0..30{let mut outer=group.clone();outer["id"]=json!(format!("group-{i}"));outer["children"]=json!([node]);node=outer;}
  doc["layers"]=json!([node]);serde_json::from_value(doc).unwrap()
 }
 #[test]
 fn exact_routes_match_borrowed_nodes_and_funded_work(){
  let doc=fixture();let pump=OriginalRetirementPump::new();let mut turn=pump.turn(1_000_000,u64::MAX,||Some(0),grant()).unwrap();let mut shape=GraphShape::default();let mut walk=GraphWalk::default();
  for _ in 0..10000{let(result,_)=turn.with_effect(|e|walk.step(&mut shape,&doc,e)).unwrap().unwrap();let(done,_)=result.unwrap();if done{break}}assert_eq!(shape.rows.len(),31);eprintln!("address={} route_bytes={} depth1_work={} depth31_work={}",std::mem::size_of::<Address>(),std::mem::size_of::<[u32;32]>(),shape.rows.get(0).unwrap().route_work,shape.rows.get(30).unwrap().route_work);
  for index in 0..shape.rows.len(){
   let mut route=CreditedRoute::default();let row_cost=shape.rows.get_source_work_demand(index).unwrap();
   let (_,_) = turn.with_effect(|e|{let mut zero=e.nested_within(grant(),0);assert_eq!(route.select(&shape,index,&mut zero).unwrap(),Default::default());let start=e.performed_work();let p=route.select(&shape,index,e).unwrap();assert_eq!(p.copied_items,1);assert_eq!(e.performed_work()-start,u128::from(row_cost+1));}).unwrap().unwrap();
   if index==0 {let foreign=OriginalRetirementPump::new();let mut other=foreign.turn(10000,u64::MAX,||Some(0),grant()).unwrap();let (result,_)=other.with_effect(|e|route.resolve(&doc,e)).unwrap().unwrap();assert!(result.is_err());}
   let expected=shape.layer(&doc,index).unwrap() as *const DrawingLayerNode;
   let (_,_) = turn.with_effect(|e|{let cost=route.work().unwrap();let mut short=e.nested_within(grant(),cost-1);assert!(route.resolve(&doc,&mut short).unwrap().is_none());let start=e.performed_work();let actual=route.resolve(&doc,e).unwrap().unwrap() as *const DrawingLayerNode;assert_eq!(actual,expected);assert_eq!(e.performed_work()-start,u128::from(cost));let p=route.clear(e).unwrap();assert_eq!(p.copied_items,1);}).unwrap().unwrap();
  }
  let mut retirement=ControlledRetirement::retain(shape);for _ in 0..100000{if retirement.terminal_is_empty(){break}let (poll,_)=turn.with_effect(|e|retirement.step(1<<20,e)).unwrap().unwrap();if let RetainedWorkPoll::Complete(result)=poll{let _=result.result.unwrap();}}
  assert!(retirement.terminal_is_empty());
 }
 #[test]
 fn boolean_child_quotes_follow_the_actual_nested_source(){
  let entries:Vec<Value>=serde_json::from_str(include_str!("FIXTURE")).unwrap();
  let mut doc=entries.iter().find(|r|r["name"]=="actual traced geometry is a Boolean operand").unwrap()["document"].clone();
  let mut group=entries.iter().find(|r|r["name"]=="hidden ancestor retains child").unwrap()["document"]["layers"][0].clone();
  group["children"]=doc["layers"].clone();doc["layers"]=json!([group]);let doc:DrawingSnapshot=serde_json::from_value(doc).unwrap();
  let pump=OriginalRetirementPump::new();let mut turn=pump.turn(1_000_000,u64::MAX,||Some(0),grant()).unwrap();let mut shape=GraphShape::default();let mut walk=GraphWalk::default();
  for _ in 0..10000{let(result,_)=turn.with_effect(|e|walk.step(&mut shape,&doc,e)).unwrap().unwrap();if result.unwrap().0{break}}assert_eq!(shape.rows.len(),4);
  let mut route=CreditedRoute::default();turn.with_effect(|e|route.select(&shape,3,e)).unwrap().unwrap().0.unwrap();
  for edge in 0..2{
   let mut operand=CreditedOperand::default();
   turn.with_effect(|e|{let mut zero=e.nested_within(grant(),0);assert_eq!(operand.prepare(&route,&doc,edge,&mut zero).unwrap().0,None);let before=e.performed_work();let (selected,p)=operand.prepare(&route,&doc,edge,e).unwrap();assert_eq!(selected,Some(true));assert_eq!(p.copied_items,1);assert_eq!(e.performed_work()-before,u128::from(route.work().unwrap()+1));}).unwrap().unwrap();
   let DrawingLayerNode::Boolean(boolean)=shape.layer(&doc,3).unwrap() else{panic!("fixture")};let expected=boolean.children.get(edge).unwrap() as &dyn Utf8Text;
   turn.with_effect(|e|{let cost=operand.work(&route).unwrap();let mut short=e.nested_within(grant(),cost-1);assert!(operand.resolve(&route,&doc,&mut short).unwrap().is_none());let before=e.performed_work();let actual=operand.resolve(&route,&doc,e).unwrap().unwrap();assert_eq!(actual as *const dyn Utf8Text as *const (),expected as *const dyn Utf8Text as *const ());assert_eq!(e.performed_work()-before,u128::from(cost));assert_eq!(operand.clear(e).unwrap().copied_items,1);}).unwrap().unwrap();
  }
  let mut end=CreditedOperand::default();turn.with_effect(|e|assert_eq!(end.prepare(&route,&doc,2,e).unwrap().0,Some(false))).unwrap().unwrap();
  turn.with_effect(|e|route.clear(e)).unwrap().unwrap().0.unwrap();
  let mut retirement=ControlledRetirement::retain(shape);for _ in 0..100000{if retirement.terminal_is_empty(){break}let (poll,_)=turn.with_effect(|e|retirement.step(1<<20,e)).unwrap().unwrap();if let RetainedWorkPoll::Complete(result)=poll{result.result.unwrap();}}assert!(retirement.terminal_is_empty());
 }

}
