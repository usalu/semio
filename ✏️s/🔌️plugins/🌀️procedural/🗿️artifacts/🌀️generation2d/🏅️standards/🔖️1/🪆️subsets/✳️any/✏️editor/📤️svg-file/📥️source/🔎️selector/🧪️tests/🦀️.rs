use super::*;
use semio_framework_artifact_flow_flow::SynapseSpec;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_os_flow::neural::{Atom, ColdRetire, Dictionary, Value, channel_output};

fn stock()->RetainedCloneGrant { RetainedCloneGrant { maximum_items:1<<20, maximum_copy_bytes:1<<28, maximum_capacity_bytes:1<<28, maximum_release_bytes:1<<28, maximum_depth:256 } }
fn grant(d:RetirementDemand)->RetainedCloneGrant { RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:d.copy_bytes, maximum_capacity_bytes:d.capacity_bytes, maximum_release_bytes:d.release_bytes, maximum_depth:d.depth } }
#[test]
fn selects_only_direct_projected_outputs_with_bounded_original_turns(){
 let laws:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 for law in laws.as_array().unwrap(){
  let mut snapshot=FlowHostSnapshot::default();snapshot.widgets.clear();snapshot.synapses.clear();let mut channels=EvalChannels::default();
  for (i,target) in law["targets"].as_array().unwrap().iter().enumerate(){
   let target=target.as_str().unwrap();let id=format!("dst-{i}");let source=format!("src-{i}");
   let widget=match target {"output-preview"=>Widget::OutputPreview{id:id.clone(),preview:Dictionary::new(),expanded:Default::default()},"output-export"=>Widget::OutputExport{id:id.clone(),format:"svg".into()},_=>Widget::InputNote{id:id.clone(),text:String::new()}};snapshot.widgets.push(widget);
   snapshot.synapses.push(SynapseSpec{id:format!("wire-{i}"),from:source.clone(),to:id,from_port:"drawing".into(),to_port:String::new()});
   let value=law["values"][i].as_str().unwrap();let drawing=if value=="nested"{Dictionary::new().insert("child",Value::Dictionary(Dictionary::with_schema("draw.drawing").insert("handle",Value::Atom(Atom::String("a".repeat(64))))))}else if value=="malformed-projection"{Dictionary::with_schema("draw.drawing").insert("handle",Value::Atom(Atom::String("a".repeat(64)))).insert("projection",Value::Atom(Atom::String("v1|broken".into())))}else if value=="nontext-projection"{Dictionary::with_schema("draw.drawing").insert("handle",Value::Atom(Atom::String("a".repeat(64)))).insert("projection",Value::Atom(Atom::Integer(1)))}else if value=="unsupported-projection"{Dictionary::with_schema("draw.drawing").insert("handle",Value::Atom(Atom::String("a".repeat(64)))).insert("projection",Value::Atom(Atom::String("unsupported".into())))}else{Dictionary::with_schema("draw.drawing").insert("handle",Value::Atom(Atom::String(value.to_owned()))).insert("projection",Value::Atom(Atom::String("{\"height\":10.0,\"width\":30.0,\"x\":0.0,\"y\":0.0}".into())))};
   channels.outputs.insert(source,channel_output("drawing",drawing));
  }
  let mut selector=FlowOutputSelector::default();let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(1),stock(),||Some(1),u64::MAX,1<<30);caller.renew_each_turn(1024,u64::MAX);let mut result=None;let mut unsupported=false;let mut fault=false;
  for _ in 0..100000 {let d=selector.next_demand(&snapshot,&channels,4096).unwrap();let g=grant(d);let denied=RetainedCloneGrant{maximum_items:0,..g};let (turn,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.bare_turn(denied,|cx|selector.step(&snapshot,&channels,cx)));assert!(matches!(turn,Ok(OutputSelection::Progress)));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(selector.next_demand(&snapshot,&channels,4096).unwrap(),d);
   match caller.bare_turn(g,|cx|selector.step(&snapshot,&channels,cx)){Ok(OutputSelection::Progress)=>{},Ok(OutputSelection::Unsupported)=>{unsupported=true;break},Ok(OutputSelection::Complete(value))=>{result=Some(value);break},Err(_)=>{unsupported=true;fault=true;break}}
  }
  if law["expect"].as_str()==Some("malformed"){assert!(fault,"malformed projection must refuse");}else if law["expect"].as_str()==Some("unsupported"){assert!(unsupported,"{}",law["name"]);if law["name"]=="unsupported-projection"{assert!(!fault,"unsupported projection must be a normal result");}}else{assert!(!unsupported);let actual=result.expect("selector did not finish");let expected=law["expect"].as_str();assert_eq!(actual.as_ref().map(|drawing|std::str::from_utf8(&drawing.handle).unwrap()),expected);}
  caller.retire(stock());channels.retire_cold();semio_os_flow::FlowHost::from_host_snapshot(snapshot).retire_cold();
 }
}
