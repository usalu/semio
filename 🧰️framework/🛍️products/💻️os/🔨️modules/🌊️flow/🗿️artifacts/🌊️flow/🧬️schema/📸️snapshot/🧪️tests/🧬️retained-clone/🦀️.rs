//! 🧪️ Native Flow cloning equals the original model and funds every cursor allocation and release.
use crate::{FlowHostSnapshot,widget_id_for};
use semio_framework_value::{OriginalRetirementFailure,RetirementDemand,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError};
use semio_framework_value::retained_clone::{RetainedCloneSource,RetainedCloneOwner,RetainedOwnedProjection};
use semio_framework_value_clone_source_testing::{admit_owned,drive::{drive,drive_reply,with_bank}};
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:4194304,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:33554432,maximum_depth:256};
const UNITS:u64=1<<20;
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn model(row:&serde_json::Value)->FlowHostSnapshot{semio_framework_pack_json::from_json_str(&row["snapshot"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()}
fn admitted(model:FlowHostSnapshot)->RetainedCloneSource<FlowHostSnapshot>{with_bank(|bank|admit_owned(bank,model,(),STOCK).result.unwrap_or_else(|_|panic!("native Flow source admission refused")).0)}
fn failed(result:Result<RetainedCloneStep,OriginalRetirementFailure>)->RetainedCloneStep{result.unwrap_or_else(|failure|panic!("original Flow turn refused: {}",failure.into_value_error()))}
fn closed_source(source:&mut RetainedCloneSource<FlowHostSnapshot>){for _ in 0..100000{if source.terminal_is_empty(){break}let g=grant(source.next_close_demand(4).unwrap());failed(drive(g,UNITS,|effect|source.close_step(4,effect)).result);}assert!(source.terminal_is_empty());}
fn closed_owner(cursor:&mut RetainedCloneOwner<FlowHostSnapshot>){for _ in 0..100000{if cursor.terminal_is_empty(){break}let g=grant(cursor.selected_close_demand(4).unwrap());for denied in [RetainedCloneGrant{maximum_items:0,..g}]{let step=failed(drive_reply(denied,UNITS,step_progress,|effect,reply,recover|if recover{cursor.recover_close_into(4,effect,reply)}else{cursor.close_into(4,effect,reply)}).result);assert_eq!(step.progress(),RetainedCloneProgress::default(),"a zero-item close grant must buy no progress");}failed(drive_reply(g,UNITS,step_progress,|effect,reply,recover|if recover{cursor.recover_close_into(4,effect,reply)}else{cursor.close_into(4,effect,reply)}).result);}assert!(cursor.terminal_is_empty());}
fn step_progress(result:&Result<RetainedCloneStep,OriginalRetirementFailure>)->RetainedCloneProgress{match result{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()}}
fn value_progress(result:&Result<RetainedCloneStep,ValueError>)->RetainedCloneProgress{match result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()}}
fn advance_with(cursor:&mut RetainedCloneOwner<FlowHostSnapshot>,source:&RetainedCloneSource<FlowHostSnapshot>,g:RetainedCloneGrant)->RetainedCloneStep{failed(drive_reply(g,UNITS,step_progress,|effect,reply,recover|if recover{cursor.recover_advance_into(source.borrow(),4,UNITS,effect,reply)}else{cursor.advance_into(source.borrow(),4,UNITS,effect,reply)}).result)}
fn advanced(cursor:&mut RetainedCloneOwner<FlowHostSnapshot>,source:&RetainedCloneSource<FlowHostSnapshot>)->RetainedCloneStep{let g=grant(cursor.advance_demands(source.borrow(),4,UNITS).unwrap());let denied=advance_with(cursor,source,RetainedCloneGrant{maximum_items:0,..g});assert_eq!(denied.progress(),RetainedCloneProgress::default(),"a zero-item grant must buy no progress");advance_with(cursor,source,g)}
fn driven<T>(grant:RetainedCloneGrant,call:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(T,RetainedCloneProgress),ValueError>)->(T,RetainedCloneProgress){
 let mut call=Some(call);let mut output=None;
 let outcome=drive(grant,UNITS,|effect|{let(value,progress)=(call.take().expect("single driven action"))(effect).unwrap_or_else(|error|panic!("original Flow action refused: {error}"));output=Some((value,progress));RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work:0})});
 failed(outcome.result);output.expect("driven action ran")
}
#[test]
fn native_flow_snapshot_clone_equals_original_model_with_exact_receipts(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("📁️cases.json")).unwrap();
 for row in cases.as_array().unwrap(){
  let original=model(row);let expected=original.clone();original.retire_cold();let mut source=admitted(model(row));let mut cursor=RetainedCloneOwner::<FlowHostSnapshot>::default();let mut done=false;
  for _ in 0..100000{if matches!(advanced(&mut cursor,&source),RetainedCloneStep::Complete(_)){done=true;break}}
  assert!(done);let g=grant(cursor.take_demand().unwrap());let mut output=None;drive_reply(g,UNITS,value_progress,|effect,reply,recover|if recover{cursor.recover_take(&mut output,effect,reply)}else{cursor.take(&mut output,effect,reply)}).result.unwrap_or_else(|error|panic!("original Flow take refused: {error}"));let output=output.unwrap();
  assert_eq!(output,expected);let ids:Vec<_>=output.widgets.iter().map(widget_id_for).collect();let expected_ids:Vec<_>=row["expectedIds"].as_array().unwrap().iter().map(|id|id.as_str().unwrap()).collect();assert_eq!(ids,expected_ids);
  let ids:Vec<_>=output.synapses.iter().map(|edge|edge.id.as_str()).collect();let expected_ids:Vec<_>=row["expectedSynapses"].as_array().unwrap().iter().map(|id|id.as_str().unwrap()).collect();assert_eq!(ids,expected_ids);
  closed_owner(&mut cursor);closed_source(&mut source);
  output.retire_cold();expected.retire_cold();
 }
}

#[test]
fn native_flow_snapshot_clone_cancels_nested_fields_with_exact_receipts(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("📁️cases.json")).unwrap();
 for row in cases.as_array().unwrap(){for stop in [1,40,140,360]{
  let mut source=admitted(model(row));let mut cursor=RetainedCloneOwner::<FlowHostSnapshot>::default();
  for _ in 0..stop{if matches!(advanced(&mut cursor,&source),RetainedCloneStep::Complete(_)){break}}
  closed_owner(&mut cursor);closed_source(&mut source);
 }}
}

#[test]
fn native_flow_snapshot_canonical_bytes_equal_original_pack_wire(){
 use semio_framework_pack_json::{ArtifactCanonicalJsonTree,ArtifactCanonicalJsonTreeCursor,retained_alias,retained_alias_demand};
 let _:Option<RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>>=None;
 let cases:serde_json::Value=serde_json::from_str(include_str!("📁️cases.json")).unwrap();
 for row in cases.as_array().unwrap(){for scalar in row["floatWords"].as_array().unwrap(){
  let value=f64::from_bits(u64::from_str_radix(scalar["bits"].as_str().unwrap(),16).unwrap());let expected_scalar=scalar["json"].as_str().unwrap();assert_eq!(semio_framework_pack_json::to_json_string(&value),expected_scalar);assert_eq!(serde_json::to_string(&value).unwrap(),expected_scalar);
  let mut model=model(row);if let crate::Widget::InputSlider{value:slot,..}=&mut model.widgets[0]{*slot=value}else{panic!("fixture starts with original native slider")}
  let expected=semio_framework_pack_json::to_json_string(&model);
  let mut source=admitted(model);
  let reference=source.borrow().project(3,|value|value as &dyn ArtifactCanonicalJsonTree);let g=grant(retained_alias_demand(reference).unwrap());let(projection,_)=driven(g,|effect|Ok(retained_alias(reference,effect)?.expect("original native projection")));
  let g=grant(ArtifactCanonicalJsonTreeCursor::constructor_demand());let(mut cursor,_)=driven(g,|_|ArtifactCanonicalJsonTreeCursor::admit(projection,g).map_err(|(error,_)|error));
  let mut actual=Vec::new();
  for _ in 0..100000{if cursor.is_complete(){break}let g=grant(cursor.next_demand().unwrap());let mut output=[0u8;64];let(step,_)=driven(g,|effect|{let step=cursor.advance(&mut output,effect)?;let progress=step.ownership.progress();Ok((step,progress))});actual.extend_from_slice(&output[..step.written_bytes])}
  assert!(cursor.is_complete());assert_eq!(actual,expected.as_bytes(),"whole native wire scalar {}",scalar["bits"]);
  closed_source(&mut source);
 }}
}
