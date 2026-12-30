//! 🧪 Draft source-bound preview laws against an authored beam.
use super::*;
use super::super::beam_resize::{BeamResizePlan,BeamResizeQuery};
use semio_framework_value::{DslValue,retained_clone::RetainedCloneGrant};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1_048_576,maximum_capacity_bytes:1_048_576,maximum_release_bytes:1_048_576,maximum_depth:256}}
#[test]
fn changed_valid_drafts_require_scoped_affine_completion(){
 let path=std::env::var("IFC_BEAM_CAPTURE").expect("set IFC_BEAM_CAPTURE");let source=crate::io::parse_ifc4x3_step(&std::fs::read_to_string(path).unwrap()).unwrap();let query=BeamResizeQuery{entity_id:41,expected_revision:[0xaa;32],instance_id:7};let mut plan=BeamResizePlan::new(&source,query).unwrap();let geometry=loop{if let Some(value)=plan.step(&source,[0xaa;32],7,false).unwrap(){break value}};
 let cases:serde_json::Value=serde_json::from_str(include_str!("ifc-native-beam-preview-cases.json")).unwrap();for case in cases.as_array().unwrap(){let fields:[DslValue;3]=std::array::from_fn(|i|semio_framework_pack_json::to_dsl_value(&case["fields"][i]));let input=BeamResizeStageInput{query,fields:[&fields[0],&fields[1],&fields[2]]};let mut preview=BeamResizePreview::default();let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(918),semio_framework_job::Generation(1));let mut turns=0;loop{turns+=1;assert!(turns<100_000);if caller.work_turn(grant(),1_000_000,|cx|preview.advance(&source,&input,geometry,Locale::En,cx)).unwrap(){break}}
  match case["outcome"].as_str().unwrap(){"unchanged"=>{assert!(matches!(preview.outcome(),Some(PreviewOutcome::Unchanged)));assert_eq!(turns,1);},"invalid"=>assert!(matches!(preview.outcome(),Some(PreviewOutcome::Invalid))),"verified"=>{let Some(PreviewOutcome::Verified(bounds))=preview.outcome()else{panic!("missing geometry")};assert!(turns>1);assert!((bounds.max[1]-24.).abs()<1e-9);},_=>panic!("case")}
  caller.retire_owned(preview,grant());caller.finish();
 }
}
#[test]
fn staged_readiness_refuses_each_orphan_axis(){
 use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue;
 let path=std::env::var("IFC_BEAM_CAPTURE").expect("set IFC_BEAM_CAPTURE");let original=crate::io::parse_ifc4x3_step(&std::fs::read_to_string(path).unwrap()).unwrap();let cases:serde_json::Value=serde_json::from_str(include_str!("ifc-native-beam-axis-cases.json")).unwrap();for case in cases.as_array().unwrap(){let mut source=original.clone();let axis=source.entities.iter_mut().find(|row|row.id==32).unwrap();axis.args[1]=case["axis"].as_u64().map(IfcValue::Reference).unwrap_or(IfcValue::Unset);axis.args[2]=case["refDirection"].as_u64().map(IfcValue::Reference).unwrap_or(IfcValue::Unset);let query=BeamResizeQuery{entity_id:41,expected_revision:[0xaa;32],instance_id:7};let mut plan=BeamResizePlan::new(&source,query).unwrap();let geometry=loop{if let Some(value)=plan.step(&source,[0xaa;32],7,false).unwrap(){break value}};let fields=[DslValue::String("5".into()),DslValue::String("0.5".into()),DslValue::String("0.8".into())];let input=BeamResizeStageInput{query,fields:[&fields[0],&fields[1],&fields[2]]};let mut preview=BeamResizePreview::default();let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(918),semio_framework_job::Generation(1));for _ in 0..100_000{if caller.work_turn(grant(),1_000_000,|cx|preview.advance(&source,&input,geometry,Locale::En,cx)).unwrap(){break}}let ready=matches!(preview.outcome(),Some(PreviewOutcome::Verified(_)));assert_eq!(ready,case["accepted"].as_bool().unwrap(),"{}",case["id"]);if !ready{assert!(matches!(preview.outcome(),Some(PreviewOutcome::Invalid)))}caller.retire_owned(preview,grant());caller.finish();}
}
