//! 🧪 Neutral affine fixture and fail-closed traversal cases.
use super::*;

fn fixture()->(IfcSnapshot,AffineQuery){
 let vectors:serde_json::Value=serde_json::from_str(include_str!("ifc-native-beam-affine-cases.json")).unwrap();let v=&vectors[0];let mut source=IfcSnapshot::default();
 for node in v["nodes"].as_array().unwrap(){let name=node["type"].as_str().unwrap();let args=node["args"].as_array().unwrap().iter().enumerate().map(|(i,x)|{
  if x.is_null(){return IfcValue::Unset}
  if let Some(items)=x.as_array(){return IfcValue::Aggregate(items.iter().map(|item|if name=="IFCSHAPEREPRESENTATION"{IfcValue::Reference(item.as_u64().unwrap())}else{IfcValue::Real(item.as_f64().unwrap())}).collect())}
  if let Some(text)=x.as_str(){return if name=="IFCRECTANGLEPROFILEDEF"{IfcValue::Enum(text.into())}else{IfcValue::String(text.into())}}
  let numeric=matches!((name,i),("IFCGEOMETRICREPRESENTATIONCONTEXT",2|3)|("IFCRECTANGLEPROFILEDEF",3|4)|("IFCEXTRUDEDAREASOLID",3));
  if numeric{IfcValue::Real(x.as_f64().unwrap())}else{IfcValue::Reference(x.as_u64().unwrap())}
 }).collect();source.entities.push(IfcEntity{id:node["id"].as_u64().unwrap(),name:name.into(),args,complex:vec![]});}
 let query=AffineQuery{beam:v["beam"].as_u64().unwrap(),body:v["body"].as_u64().unwrap(),solid:v["solid"].as_u64().unwrap(),profile:v["profile"].as_u64().unwrap(),revision:[0xaa;32],instance:7,length:v["length"].as_f64().unwrap(),width:v["width"].as_f64().unwrap(),height:v["height"].as_f64().unwrap()};(source,query)
}
fn run(source:&IfcSnapshot,query:AffineQuery)->Result<AffineBounds,AffineError>{let mut work=AffineWork::new(source,query)?;for _ in 0..(source.entities.len()+2)*(MAX_NODES+1)+MAX_DEPTH*4{if let Some(bounds)=work.step(source,query.revision,query.instance,false)?{return Ok(bounds)}}Err(AffineError::Limit)}
#[test]
fn neutral_rotated_storey_bounds(){let (source,query)=fixture();let b=run(&source,query).unwrap();for i in 0..3{assert!((b.min[i]-[7.8,19.,5.][i]).abs()<1e-9);assert!((b.max[i]-[8.2,23.,5.6][i]).abs()<1e-9);}}
#[test]
fn rejects_cycle_duplicate_collapsed_stale_and_cancellation(){
 let (mut source,query)=fixture();let node=source.entities.iter_mut().find(|row|row.id==8).unwrap();node.args[0]=IfcValue::Reference(34);assert!(run(&source,query).is_err());
 let (mut source,query)=fixture();source.entities.push(source.entities[0].clone());assert!(matches!(run(&source,query),Err(AffineError::Duplicate)));
 let (mut source,query)=fixture();source.entities.iter_mut().find(|row|row.id==26).unwrap().args[0]=IfcValue::Aggregate(vec![IfcValue::Real(1e300),IfcValue::Real(20.),IfcValue::Real(5.)]);assert!(run(&source,query).is_err());
 let (mut source,query)=fixture();source.entities.retain(|row|row.id!=33);assert!(matches!(run(&source,query),Err(AffineError::Missing)));
 let (mut source,query)=fixture();source.entities.iter_mut().find(|row|row.id==33).unwrap().args[0]=IfcValue::Aggregate(vec![IfcValue::Real(0.),IfcValue::Real(0.),IfcValue::Real(0.)]);assert!(run(&source,query).is_err());
 let (source,query)=fixture();let mut work=AffineWork::new(&source,query).unwrap();assert!(matches!(work.step(&source,[0xbb;32],7,false),Err(AffineError::Stale)));assert!(matches!(work.step(&source,query.revision,7,true),Err(AffineError::Cancelled)));
}
#[test]
fn large_unrelated_model_is_admitted_and_cancellation_remains_prompt(){
 let (mut source,query)=fixture();for id in 100..800{source.entities.push(IfcEntity{id,name:"IFCGROUP".into(),args:vec![],complex:vec![]});}
 let b=run(&source,query).unwrap();assert!((b.max[1]-23.).abs()<1e-9);
 let mut work=AffineWork::new(&source,query).unwrap();for _ in 0..300{assert!(work.step(&source,query.revision,query.instance,false).unwrap().is_none())}assert!(matches!(work.step(&source,query.revision,query.instance,true),Err(AffineError::Cancelled)));
}
#[test]
fn sorted_authority_enables_binary_lookup_and_rejects_source_race(){
 use super::super::beam_resize::{BeamResizePlan,BeamResizeQuery};
 let path=std::env::var("IFC_BEAM_CAPTURE").expect("set IFC_BEAM_CAPTURE");let source=crate::io::parse_ifc4x3_step(&std::fs::read_to_string(path).unwrap()).unwrap();let query=BeamResizeQuery{entity_id:41,expected_revision:[0xaa;32],instance_id:7};let mut plan=BeamResizePlan::new(&source,query).unwrap();let admission=loop{if let Some(value)=plan.step(&source,[0xaa;32],7,false).unwrap(){break value}};let proof=admission.sorted_roster().unwrap();let aq=AffineQuery{beam:41,body:39,solid:38,profile:37,revision:[0xaa;32],instance:7,length:4.,width:0.4,height:0.6};let mut fast=AffineWork::new(&source,aq).unwrap().with_sorted(&source,Some(proof)).unwrap();let mut slow=AffineWork::new(&source,aq).unwrap();let(mut fast_steps,mut slow_steps)=(0,0);let a=loop{fast_steps+=1;if let Some(value)=fast.step(&source,[0xaa;32],7,false).unwrap(){break value}};let b=loop{slow_steps+=1;if let Some(value)=slow.step(&source,[0xaa;32],7,false).unwrap(){break value}};assert_eq!(a.min,b.min);assert_eq!(a.max,b.max);assert!(fast_steps<slow_steps);let other=source.clone();assert!(matches!(AffineWork::new(&other,aq).unwrap().with_sorted(&other,Some(proof)),Err(AffineError::Stale)));
}
#[test]
fn axis_and_reference_must_be_provided_together(){let cases:serde_json::Value=serde_json::from_str(include_str!("ifc-native-beam-axis-cases.json")).unwrap();for case in cases.as_array().unwrap(){let(mut source,query)=fixture();let axis=source.entities.iter_mut().find(|row|row.id==32).unwrap();axis.args[1]=case["axis"].as_u64().map(IfcValue::Reference).unwrap_or(IfcValue::Unset);axis.args[2]=case["refDirection"].as_u64().map(IfcValue::Reference).unwrap_or(IfcValue::Unset);assert_eq!(run(&source,query).is_ok(),case["accepted"].as_bool().unwrap(),"{}",case["id"]);}}
