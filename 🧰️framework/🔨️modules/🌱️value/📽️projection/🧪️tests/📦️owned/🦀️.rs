use semio_framework_test_fixtures::fixture_text;
use super::*;

#[derive(crate::RetireOwned,crate::SnapshotProjection)]
#[value(crate="crate")]
struct OwnedRecord{schema:String,bytes:Vec<u8>,dictionary:Option<Vec<u8>>}
impl Clone for OwnedRecord{fn clone(&self)->Self{panic!("whole record projection must never clone")}}

fn project_owned(count:usize,schema:&str,octet:u8,optional:bool,cut:Option<usize>){
 let value=OwnedRecord{schema:schema.into(),bytes:vec![octet;count],dictionary:optional.then(||vec![octet;count])};
 
 
 let mut source=crate::projection_test_source(value);
 let pointer=source.borrow().get().bytes.as_ptr();let optional_pointer=source.borrow().get().dictionary.as_ref().map(Vec::as_ptr);
 let mut cursor=OwnedRecord::projection_seed();assert!(std::mem::size_of::<Option<<OwnedRecord as SnapshotProjection>::Projection>>()<=OwnedRecord::projection_birth_demand().copy_bytes);assert_eq!(observe_retirement_allocations(||OwnedRecord::projection_seed()).1,(0,0));
 let mut turns=0;
 while !cursor.ready()&&cut.is_none_or(|cut|turns<cut){
  let d=cursor.demands(source.borrow(),4096,1_000_000).unwrap();let grant=funded(d);
  for denied in denials(grant,d){
   let(step,heap)={let(o,h)=drive::advance(&mut cursor,source.borrow(),4096,1_000_000,denied);(o.result.unwrap(),h)};
   assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));assert_eq!(cursor.demands(source.borrow(),4096,1_000_000).unwrap(),d);
  }
  let(step,heap)={let(o,h)=drive::advance(&mut cursor,source.borrow(),4096,1_000_000,grant);(o.result.unwrap(),h)};
  assert!(step.progress().fits(grant));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));turns+=1;assert!(turns<count.saturating_mul(4).saturating_add(schema.len()).saturating_add(256));
 }
 if cursor.ready()&&cut.is_none(){
  let d=cursor.take_demand().unwrap();let grant=funded(d);
  assert!(drive::take(&mut cursor,RetainedCloneGrant{maximum_items:0,..grant}).0.result.unwrap().is_none());
  let(output,p)=drive::take(&mut cursor,grant).0.result.unwrap().unwrap();assert!(p.fits(grant));
  assert_eq!(output.schema,schema);assert_eq!(output.bytes,vec![octet;count]);assert_eq!(output.dictionary,optional.then(||vec![octet;count]));
  if count>0{assert_ne!(output.bytes.as_ptr(),pointer);}
  drain(output);
 }
 drive::begin_close_quoted(&mut cursor).0.result.unwrap();for _ in 0..100000{
  if cursor.terminal_is_empty(){break;}let d=cursor.close_demands(4096).unwrap();let grant=funded(d);
  let(step,heap)={let(o,h)=drive::close_step(&mut cursor,4096,RetainedCloneGrant{maximum_items:0,..grant});(o.result.unwrap(),h)};assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));
  let(step,heap)={let(o,h)=drive::close_step(&mut cursor,4096,grant);(o.result.unwrap(),h)};assert!(step.progress().fits(grant));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));
 }
 assert!(cursor.terminal_is_empty());assert_eq!(source.borrow().get().bytes.as_ptr(),pointer);assert_eq!(source.borrow().get().bytes.len(),count);assert_eq!(source.borrow().get().dictionary.as_ref().map(Vec::as_ptr),optional_pointer);
 assert_eq!(observe_retirement_allocations(||drop(cursor)).1,(0,0));
 effect::close_source(&mut source);
 assert!(source.terminal_is_empty());
}

#[test]
fn owned_snapshot_projection_composes_real_string_and_byte_fields_with_exact_custody(){
 let corpus:serde_json::Value=serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/📦️owned/🔣️.json")).unwrap();
 for row in corpus["cases"].as_array().unwrap(){let count=row["count"].as_u64().unwrap()as usize;let schema=row["schema"].as_str().unwrap();let octet=row["octet"].as_u64().unwrap()as u8;let optional=row["optionalPayload"].as_bool().unwrap();project_owned(count,schema,octet,optional,None);for cut in corpus["cancelCuts"].as_array().unwrap(){project_owned(count,schema,octet,optional,Some(cut.as_u64().unwrap()as usize));}}
}

/// 🫱️ Funded associated output handoff retains denied candidates and moves only their owned handle.
#[test]
fn owned_projection_field_output_handoff_preserves_candidate_and_projected_custody(){
 use crate::snapshot_projection::{ProjectionField,ProjectionOutput};
 use std::mem::size_of;
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/📦️owned/🔣️.json")).unwrap();assert_eq!(law["outputHandoffs"].as_array().unwrap().len(),8);
 let value=OwnedRecord{schema:"handoff".into(),bytes:vec![17;3],dictionary:None};
 let mut original=crate::projection_test_source(value);
 let original_pointer=original.borrow().get().bytes.as_ptr();let mut field=ProjectionField::<OwnedRecord>::default();assert!(field.take_output_demand().is_err());
 for _ in 0..10000{if field.ready(){break;}let d=field.demands(original.borrow(),4096,1_000_000).unwrap();let g=funded(d);let(step,heap)={let(o,h)=effect::field::advance(&mut field,original.borrow(),4096,1_000_000,g);(o.result.unwrap(),h)};assert!(step.progress().fits(g));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}
 assert!(field.ready());let d=field.take_output_demand().unwrap();assert_eq!(d,RetirementDemand{copy_bytes:2*size_of::<<OwnedRecord as SnapshotProjection>::Output>(),depth:1,..Default::default()});let g=funded(d);
 for denied in [RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..g},RetainedCloneGrant{maximum_depth:0,..g}]{let(result,heap)={let(o,h)=effect::field::take_output(&mut field,denied);(o.result.unwrap(),h)};assert!(result.is_none());assert_eq!(heap,(0,0));assert!(field.ready());assert_eq!(field.take_output_demand().unwrap(),d);assert_eq!(original.borrow().get().bytes.as_ptr(),original_pointer);}
 let((mut output,receipt),heap)={let(o,h)=effect::field::take_output(&mut field,g);(o.result.unwrap().unwrap(),h)};assert!(receipt.fits(g));assert_eq!(heap,(0,0));assert!(!field.ready());assert!(field.take_output_demand().is_err());assert!(field.demands(original.borrow(),4096,1_000_000).is_err());let(result,heap)=effect::field::advance(&mut field,original.borrow(),4096,1_000_000,g);assert_eq!(result.work,0);assert!(result.result.is_err());assert_eq!(heap,(0,0));let projected:&OwnedRecord=output.projected_value();let pointer=projected.bytes.as_ptr();assert_eq!(projected.bytes,[17;3]);let projected:&mut OwnedRecord=output.projected_value_mut();projected.bytes[0]=23;assert_eq!(original.borrow().get().bytes,[17;3]);
 let mut intermediate=crate::projection_test_source(output);assert_eq!(intermediate.borrow().get().bytes.as_ptr(),pointer);assert_eq!(intermediate.borrow().get().bytes,[23,17,17]);
 effect::field::begin_close_quoted(&mut field).0.result.unwrap();effect::field::close_all(&mut field);assert!(field.terminal_is_empty());assert!(field.take_output_demand().is_err());drop(field);
 effect::close_source(&mut intermediate);assert!(intermediate.terminal_is_empty());
 effect::close_source(&mut original);assert!(original.terminal_is_empty());
}

/// 🫧️ Zero-sized output handoff still requires item and depth authority without inventing payload bytes.
#[test]
fn zero_sized_projection_field_output_handoff_requires_only_its_real_axes(){
 use crate::snapshot_projection::ProjectionField;
 let mut source=crate::projection_test_source(());let mut field=ProjectionField::<()>::default();
 for _ in 0..128{if field.ready(){break;}let d=field.demands(source.borrow(),4096,1_000_000).unwrap();let g=funded(d);let(step,heap)={let(o,h)=effect::field::advance(&mut field,source.borrow(),4096,1_000_000,g);(o.result.unwrap(),h)};assert!(step.progress().fits(g));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}assert!(field.ready());let d=field.take_output_demand().unwrap();assert_eq!(d,RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<()>>(),depth:1,..Default::default()});let g=funded(d);
 for denied in [RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_depth:0,..g}]{let(result,heap)={let(o,h)=effect::field::take_output(&mut field,denied);(o.result.unwrap(),h)};assert!(result.is_none());assert_eq!(heap,(0,0));assert_eq!(field.take_output_demand().unwrap(),d);}
 let(((),receipt),heap)={let(o,h)=effect::field::take_output(&mut field,g);(o.result.unwrap().unwrap(),h)};assert!(receipt.fits(g));assert_eq!(heap,(0,0));effect::field::begin_close_quoted(&mut field).0.result.unwrap();effect::field::close_all(&mut field);assert!(field.terminal_is_empty());drop(field);
 effect::close_source(&mut source);assert!(source.terminal_is_empty());
}
