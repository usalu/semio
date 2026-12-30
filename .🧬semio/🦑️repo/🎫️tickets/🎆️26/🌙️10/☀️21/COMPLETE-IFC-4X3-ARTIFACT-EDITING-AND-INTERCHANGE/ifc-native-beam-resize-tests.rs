//! 🧪 Neutral contract tests for the native beam resize planner.
use super::*;

fn row(id:u64,name:&str,args:Vec<IfcValue>)->IfcEntity{IfcEntity{id,name:name.into(),args,complex:vec![]}}
fn fixture()->IfcSnapshot{
 let mut beam=vec![IfcValue::Unset;9];beam[6]=IfcValue::Reference(40);
 let shape=vec![IfcValue::Unset,IfcValue::Unset,IfcValue::Aggregate(vec![IfcValue::Reference(39)])];
 let body=vec![IfcValue::Unset,IfcValue::String("Body".into()),IfcValue::String("SweptSolid".into()),IfcValue::Aggregate(vec![IfcValue::Reference(38)])];
 let solid=vec![IfcValue::Reference(37),IfcValue::Unset,IfcValue::Unset,IfcValue::Real(4.0)];
 let profile=vec![IfcValue::Enum("AREA".into()),IfcValue::Unset,IfcValue::Unset,IfcValue::Real(0.4),IfcValue::Real(0.6)];
 let mut snapshot=IfcSnapshot::default();snapshot.header.file_schema=vec![IfcValue::Aggregate(vec![IfcValue::String("IFC4X3_ADD2".into())])];snapshot.entities=vec![row(41,"IFCBEAM",beam),row(40,"IFCPRODUCTDEFINITIONSHAPE",shape),row(39,"IFCSHAPEREPRESENTATION",body),row(38,"IFCEXTRUDEDAREASOLID",solid),row(37,"IFCRECTANGLEPROFILEDEF",profile)];snapshot
}
fn command()->ResizeRectangularBeam{let v:serde_json::Value=serde_json::from_str(include_str!("ifc-beam-section-cases.json")).unwrap();ResizeRectangularBeam{entity_id:41,expected_revision:[0xaa;32],instance_id:7,length:v["after"]["length"].as_f64().unwrap(),width:v["after"]["width"].as_f64().unwrap(),height:v["after"]["height"].as_f64().unwrap()}}
fn query()->BeamResizeQuery{BeamResizeQuery{entity_id:41,expected_revision:[0xaa;32],instance_id:7}}
fn admit(snapshot:&IfcSnapshot)->Result<BeamResizeAdmission,&'static str>{let mut work=BeamResizePlan::new(snapshot,query())?;for _ in 0..100_000{if let Some(result)=work.step(snapshot,[0xaa;32],7,false)?{return Ok(result)}}Err("test.limit")}
fn drain(snapshot:&IfcSnapshot,cmd:ResizeRectangularBeam)->Result<[IfcMutation;3],&'static str>{admit(snapshot)?.mutations(snapshot,cmd,[0xaa;32],7,false)}

#[test]
fn neutral_vector_plans_three_atomic_leaves_without_mutating_source(){
 let source=fixture();let before=source.clone();let admitted=admit(&source).unwrap();assert_eq!((admitted.length,admitted.width,admitted.height),(4.0,0.4,0.6));let mutations=admitted.mutations(&source,command(),[0xaa;32],7,false).unwrap();assert_eq!(source,before);
 let expected=[(38,3,5.0),(37,3,0.5),(37,4,0.8)];for (mutation,(id,index,value)) in mutations.iter().zip(expected){let IfcMutation::SetEntityArg(edit)=mutation else{panic!("unexpected mutation")};assert_eq!((edit.id,edit.index,&edit.value),(id,index,&IfcValue::Real(value)));}
}
#[test]
fn denies_shared_profile_shape_solid_and_header_references(){
 for target in [37,38,39,40]{let mut source=fixture();source.entities.push(row(100,"IFCGROUP",vec![IfcValue::Aggregate(vec![IfcValue::Reference(target)])]));assert!(drain(&source,command()).is_err());}
 for header in 0..3{let mut source=fixture();let values=match header{0=>&mut source.header.file_description,1=>&mut source.header.file_name,_=>&mut source.header.file_schema};values.push(IfcValue::Aggregate(vec![IfcValue::Reference(37)]));assert!(drain(&source,command()).is_err());}
}
#[test]
fn denies_stale_cancel_duplicate_and_invalid_values(){
 let source=fixture();let admitted=admit(&source).unwrap();for bad in [0.0,-1.0,f64::INFINITY,f64::NAN]{for field in 0..3{let mut input=command();match field{0=>input.length=bad,1=>input.width=bad,_=>input.height=bad};assert!(admitted.mutations(&source,input,[0xaa;32],7,false).is_err());}}
 let mut work=BeamResizePlan::new(&source,query()).unwrap();assert!(work.step(&source,[0xbb;32],7,false).is_err());let mut work=BeamResizePlan::new(&source,query()).unwrap();assert!(work.step(&source,[0xaa;32],7,true).is_err());let mut work=BeamResizePlan::new(&source,query()).unwrap();assert!(work.step(&source,[0xaa;32],8,false).is_err());let mut duplicate=fixture();duplicate.entities.push(duplicate.entities[0].clone());assert!(drain(&duplicate,command()).is_err());
 let other=source.clone();let mut work=BeamResizePlan::new(&source,query()).unwrap();assert!(work.step(&other,[0xaa;32],7,false).is_err());assert!(admitted.mutations(&source,command(),[0xbb;32],7,false).is_err());assert!(admitted.mutations(&source,command(),[0xaa;32],7,true).is_err());assert!(admitted.mutations(&other,command(),[0xaa;32],7,false).is_err());
}
#[test]
fn denies_nonrectangular_and_ambiguous_body(){
 let mut source=fixture();source.entities[4].name="IFCCIRCLEPROFILEDEF".into();assert!(drain(&source,command()).is_err());
 let mut source=fixture();source.entities[2].args[3]=IfcValue::Aggregate(vec![IfcValue::Reference(38),IfcValue::Reference(38)]);assert!(drain(&source,command()).is_err());
 let mut source=fixture();source.entities[4].args[3]=IfcValue::Real(0.0);assert!(drain(&source,command()).is_err());
}
#[test]
fn integer_lexical_dimensions_are_exact_or_refused(){let mut source=fixture();source.entities[3].args[3]=IfcValue::Integer(4);source.entities[4].args[3]=IfcValue::Integer(1);source.entities[4].args[4]=IfcValue::Integer(2);let admitted=admit(&source).unwrap();assert_eq!((admitted.length,admitted.width,admitted.height),(4.0,1.0,2.0));source.entities[4].args[3]=IfcValue::Integer(9_007_199_254_740_993);assert!(admit(&source).is_err());}
#[test]
fn sorted_proof_is_bound_to_source_and_authority(){let mut source=fixture();assert!(admit(&source).unwrap().sorted_roster().is_none());source.entities.sort_by_key(|row|row.id);let proof=admit(&source).unwrap().sorted_roster().unwrap();assert!(proof.matches(&source,[0xaa;32],7));assert!(!proof.matches(&source.clone(),[0xaa;32],7));assert!(!proof.matches(&source,[0xbb;32],7));assert!(!proof.matches(&source,[0xaa;32],8));source.entities.push(row(100,"IFCGROUP",vec![]));source.entities.push(row(100,"IFCGROUP",vec![]));assert!(admit(&source).unwrap().sorted_roster().is_none());}
#[test]
fn rejects_nonrepresentable_local_extents_area_and_volume(){
 let source=fixture();let admitted=admit(&source).unwrap();
 let vectors:serde_json::Value=serde_json::from_str(include_str!("ifc-native-beam-resize-local-extents-cases.json")).unwrap();
 for vector in vectors.as_array().unwrap() {
  let mut input=command();input.length=vector["length"].as_f64().unwrap();input.width=vector["width"].as_f64().unwrap();input.height=vector["height"].as_f64().unwrap();
  assert_eq!(admitted.mutations(&source,input,[0xaa;32],7,false).is_ok(),vector["accepted"].as_bool().unwrap());
 }
}
