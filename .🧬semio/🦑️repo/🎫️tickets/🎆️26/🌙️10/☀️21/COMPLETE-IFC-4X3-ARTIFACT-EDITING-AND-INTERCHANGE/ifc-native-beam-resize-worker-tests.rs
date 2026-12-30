//! 🧪 Draft retained resize laws against the authored native IFC export.
use super::*;
use semio_plugin::{AppOperationContext,HistoryView,NoConfig,artifact_app_laws::OriginalWorkFixture};
use semio_plugin::retained_command::ArtifactCommandSnapshotRead;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{IfcEntity,IfcValue};
use std::sync::Arc;

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1_048_576,maximum_capacity_bytes:1_048_576,maximum_release_bytes:1_048_576,maximum_depth:256}}
fn authored()->IfcSnapshot{let path=std::env::var("IFC_BEAM_CAPTURE").expect("set IFC_BEAM_CAPTURE to the ticket authored IFC");crate::io::parse_ifc4x3_step(&std::fs::read_to_string(path).unwrap()).unwrap()}
fn envelope()->DslValue{semio_framework_pack_json::to_dsl_value(&serde_json::json!({"entityId":"41","expectedRevision":"aa".repeat(32),"instanceId":7,"length":5,"width":0.5,"height":0.8}))}
fn operation(revision:[u8;32],instance:u32)->AppOperationContext{AppOperationContext{app_instance_id:instance,parent_document_id:"beam-law".into(),operation_id:918,generation:1,canonical_base_revision:revision,retained:grant(),authoring_seed:"beam-law".into()}}

#[test]
fn original_worker_refuses_before_emitting_for_invalid_fixture_cases(){
 let vectors:serde_json::Value=serde_json::from_str(include_str!("ifc-native-beam-resize-worker-cases.json")).unwrap();
 for row in vectors.as_array().unwrap(){if row["accept"].as_bool().unwrap(){continue}let case=row["case"].as_str().unwrap();let mut snapshot=authored();
  if case=="shared-profile"{snapshot.entities.push(IfcEntity{id:900,name:"IFCGROUP".into(),args:vec![IfcValue::Reference(37)],complex:vec![]});}
  if case=="duplicate-profile-id"{let duplicate=snapshot.entities.iter().find(|row|row.id==37).unwrap().clone();snapshot.entities.push(duplicate);}
  if case=="header-reference"{snapshot.header.file_name.push(IfcValue::Reference(37));}
  if case=="collapsed-translation"{snapshot.entities.iter_mut().find(|row|row.id==26).unwrap().args[0]=IfcValue::Aggregate(vec![IfcValue::Real(1e300),IfcValue::Real(20.),IfcValue::Real(5.)]);}
  let source=Arc::new(snapshot);let before=source.as_ref().clone();let mut command=Ifc4x3EditCommand::ResizeRectangularBeam{application:envelope()};
  let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(918),semio_framework_job::Generation(1));let mut work=BeamResizeWork::default();assert!(caller.work_turn(grant(),1_000_000,|cx|work.receive_original_command(&mut command,cx)).unwrap());
  let config=NoConfig{};let history=HistoryView::empty();let interaction=Default::default();let hover=Default::default();let operation=operation(if case=="stale-revision"{[0xbb;32]}else{[0xaa;32]},if case=="wrong-instance"{8}else{7});
  let input=ArtifactCommandInputs{command:&command,snapshot:source.as_ref(),snapshot_owner:Some(&source),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&operation};
  if case=="cancelled"{caller.cancel().cancel_now();}
  let mut refused=false;for _ in 0..1_000_000{match caller.work_turn(grant(),1_000_000,|cx|work.step(&input,cx)){Ok(ArtifactCommandWorkStep::Complete(_))=>panic!("unexpected publication: {case}"),Ok(_)=>{},Err(_)=>{refused=true;break}}}assert!(refused,"{case}");
  assert_eq!(source.as_ref(),&before);
  work.begin_close();for _ in 0..100_000{if work.terminal_is_empty(){break}caller.close(&mut work,grant()).unwrap();}assert!(work.terminal_is_empty());caller.retire_owned(command,grant());caller.finish();
 }
}

#[test]
fn authored_worker_emits_three_invertible_mutations_once(){
 use protocol::ColdMutation;
 let source=Arc::new(authored());let before=source.as_ref().clone();let mut command=Ifc4x3EditCommand::ResizeRectangularBeam{application:envelope()};let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(918),semio_framework_job::Generation(1));let mut work=BeamResizeWork::default();assert!(caller.work_turn(grant(),1_000_000,|cx|work.receive_original_command(&mut command,cx)).unwrap());
 let config=NoConfig{};let history=HistoryView::empty();let interaction=Default::default();let hover=Default::default();let operation=operation([0xaa;32],7);let input=ArtifactCommandInputs{command:&command,snapshot:source.as_ref(),snapshot_owner:Some(&source),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&operation};
 let mut output=None;for _ in 0..1_000_000{if let ArtifactCommandWorkStep::Complete(emit)=caller.work_turn(grant(),1_000_000,|cx|work.step(&input,cx)).unwrap(){output=Some(emit);break}}let emit=output.expect("one batch");assert_eq!(emit.artifact_mutations.len(),3);assert!(caller.work_turn(grant(),1_000_000,|cx|work.step(&input,cx)).is_err());
 let mut actual=before.clone();let mut inverse=Vec::new();for mutation in &emit.artifact_mutations{inverse.push(mutation.inverse(&actual).unwrap());actual=protocol::apply_diff_cold(mutation.diff(&actual).diff(),&actual).unwrap();}let changed=actual.clone();for group in inverse.into_iter().rev(){for mutation in group{actual=protocol::apply_diff_cold(mutation.diff(&actual).diff(),&actual).unwrap();}}assert_eq!(actual,before);for mutation in &emit.artifact_mutations{actual=protocol::apply_diff_cold(mutation.diff(&actual).diff(),&actual).unwrap();}assert_eq!(actual,changed);assert_eq!(source.as_ref(),&before);
 work.begin_close();for _ in 0..100_000{if work.terminal_is_empty(){break}caller.close(&mut work,grant()).unwrap();}assert!(work.terminal_is_empty());caller.retire_owned(emit,grant());caller.retire_owned(command,grant());caller.finish();
}

#[test]
fn original_reserve_failure_and_overcapacity_retain_then_close_owner(){
 for count in [usize::MAX,4]{let source=Arc::new(authored());let before=source.as_ref().clone();let mut command=Ifc4x3EditCommand::ResizeRectangularBeam{application:envelope()};let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(918),semio_framework_job::Generation(1));let mut work=BeamResizeWork::default();assert!(caller.work_turn(grant(),1_000_000,|cx|work.receive_original_command(&mut command,cx)).unwrap());
  let config=NoConfig{};let history=HistoryView::empty();let interaction=Default::default();let hover=Default::default();let operation=operation([0xaa;32],7);let input=ArtifactCommandInputs{command:&command,snapshot:source.as_ref(),snapshot_owner:Some(&source),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&operation};
  for _ in 0..1_000_000{if matches!(work.phase,Phase::Batch){break}assert!(!matches!(caller.work_turn(grant(),1_000_000,|cx|work.step(&input,cx)).unwrap(),ArtifactCommandWorkStep::Complete(_)));}assert!(matches!(work.phase,Phase::Batch));
  let denied=RetainedCloneGrant{maximum_capacity_bytes:0,..grant()};assert!(matches!(caller.work_turn(denied,1_000_000,|cx|work.step(&input,cx)).unwrap(),ArtifactCommandWorkStep::Pending{..}));assert!(work.pending.is_none());
  TEST_RESERVE_COUNT.with(|mode|mode.set(count));let mut refused=false;for _ in 0..10_000{match caller.work_turn(grant(),1_000_000,|cx|work.step(&input,cx)){Ok(ArtifactCommandWorkStep::Complete(_))=>panic!("reserve unexpectedly published"),Ok(_)=>{},Err(_)=>{refused=true;break}}}TEST_RESERVE_COUNT.with(|mode|mode.set(3));assert!(refused);if count==4{assert!(work.pending.as_ref().unwrap().capacity()>=4);}assert_eq!(source.as_ref(),&before);
  work.begin_close();for _ in 0..100_000{if work.terminal_is_empty(){break}caller.close(&mut work,grant()).unwrap();}assert!(work.terminal_is_empty());caller.retire_owned(command,grant());caller.finish();
 }
}

#[test]
fn changing_source_revision_or_instance_after_binding_refuses(){
 for case in ["source","revision","instance"]{let source=Arc::new(authored());let other=Arc::new(source.as_ref().clone());let mut command=Ifc4x3EditCommand::ResizeRectangularBeam{application:envelope()};let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(918),semio_framework_job::Generation(1));let mut work=BeamResizeWork::default();assert!(caller.work_turn(grant(),1_000_000,|cx|work.receive_original_command(&mut command,cx)).unwrap());
  let config=NoConfig{};let history=HistoryView::empty();let interaction=Default::default();let hover=Default::default();let base=operation([0xaa;32],7);let input=ArtifactCommandInputs{command:&command,snapshot:source.as_ref(),snapshot_owner:Some(&source),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&base),config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&base};assert!(caller.work_turn(grant(),1_000_000,|cx|work.step(&input,cx)).is_ok());
  let altered=operation(if case=="revision"{[0xbb;32]}else{[0xaa;32]},if case=="instance"{8}else{7});let owner=if case=="source"{&other}else{&source};let input=ArtifactCommandInputs{command:&command,snapshot:owner.as_ref(),snapshot_owner:Some(owner),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&altered),config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&altered};assert!(caller.work_turn(grant(),1_000_000,|cx|work.step(&input,cx)).is_err(),"{case}");
  work.begin_close();for _ in 0..100_000{if work.terminal_is_empty(){break}caller.close(&mut work,grant()).unwrap();}assert!(work.terminal_is_empty());caller.retire_owned(command,grant());caller.finish();
 }
}

#[test]
fn equal_revision_does_not_exchange_two_instance_sources(){
 let source_a=Arc::new(authored());let source_b=Arc::new(source_a.as_ref().clone());let mut command_a=Ifc4x3EditCommand::ResizeRectangularBeam{application:envelope()};let payload=serde_json::json!({"entityId":"41","expectedRevision":"aa".repeat(32),"instanceId":8,"length":5,"width":0.5,"height":0.8});let mut command_b=Ifc4x3EditCommand::ResizeRectangularBeam{application:semio_framework_pack_json::to_dsl_value(&payload)};
 let mut caller_a=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(918),semio_framework_job::Generation(1));let mut caller_b=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(919),semio_framework_job::Generation(1));let mut work_a=BeamResizeWork::default();let mut work_b=BeamResizeWork::default();assert!(caller_a.work_turn(grant(),1_000_000,|cx|work_a.receive_original_command(&mut command_a,cx)).unwrap());assert!(caller_b.work_turn(grant(),1_000_000,|cx|work_b.receive_original_command(&mut command_b,cx)).unwrap());
 let config=NoConfig{};let history=HistoryView::empty();let interaction=Default::default();let hover=Default::default();let a=operation([0xaa;32],7);let mut b=operation([0xaa;32],8);b.operation_id=919;
 let input_a=ArtifactCommandInputs{command:&command_a,snapshot:source_a.as_ref(),snapshot_owner:Some(&source_a),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&a),config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&a};let input_b=ArtifactCommandInputs{command:&command_b,snapshot:source_b.as_ref(),snapshot_owner:Some(&source_b),snapshot_read:ArtifactCommandSnapshotRead::unavailable(&b),config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&b};
 assert!(caller_a.work_turn(grant(),1_000_000,|cx|work_a.step(&input_a,cx)).is_ok());assert!(caller_b.work_turn(grant(),1_000_000,|cx|work_b.step(&input_b,cx)).is_ok());assert!(caller_a.work_turn(grant(),1_000_000,|cx|work_a.step(&input_b,cx)).is_err());assert!(caller_b.work_turn(grant(),1_000_000,|cx|work_b.step(&input_a,cx)).is_err());
 work_a.begin_close();work_b.begin_close();for _ in 0..100_000{if work_a.terminal_is_empty()&&work_b.terminal_is_empty(){break}if !work_a.terminal_is_empty(){caller_a.close(&mut work_a,grant()).unwrap();}if !work_b.terminal_is_empty(){caller_b.close(&mut work_b,grant()).unwrap();}}assert!(work_a.terminal_is_empty()&&work_b.terminal_is_empty());caller_a.retire_owned(command_a,grant());caller_b.retire_owned(command_b,grant());caller_a.finish();caller_b.finish();
}
