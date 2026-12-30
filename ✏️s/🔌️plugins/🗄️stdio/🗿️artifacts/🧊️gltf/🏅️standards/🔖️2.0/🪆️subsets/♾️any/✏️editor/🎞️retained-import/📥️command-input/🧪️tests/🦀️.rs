//! 🧪️ Original glTF command intake is metered before decoding.
use super::*;
use semio_framework_value::DslValue;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
#[test]
fn command_yields_then_moves_its_original_payload(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/fixture.json")).unwrap();let payload=fixture["cases"][0]["payload"].as_str().unwrap().to_owned();let pointer=payload.as_ptr();let mut args=DslValue::object([("payload".into(),DslValue::String(payload))]);let mut input=CommandInput::new(64*1024*1024,256*1024*1024);let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();
 caller.work_turn(grant,0,|cx|{assert!(!input.receive(&mut args,cx)?);Ok(())}).unwrap();assert_eq!(args.get("payload").unwrap().as_str().unwrap().as_ptr(),pointer);
 for _ in 0..1000{if input.withdrawn(){break}caller.work_turn(grant,4096,|cx|{input.receive(&mut args,cx)?;Ok(())}).unwrap()}assert!(input.withdrawn());assert_eq!(input.intake.source().unwrap().as_ptr(),pointer);
 for _ in 0..1000{if input.intake.ready(){break}caller.work_turn(grant,4096,|cx|{input.advance(cx)?;Ok(())}).unwrap()}for _ in 0..1000{if input.output_mut().is_some(){break}caller.work_turn(grant,4096,|cx|{input.handoff(cx)?;Ok(())}).unwrap()}let output=input.output_mut().unwrap().take().unwrap();let expected:Vec<u8>=fixture["cases"][0]["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();assert_eq!(output,expected);caller.retire_owned(output,grant);for _ in 0..10000{if input.empty(){break}caller.work_turn(grant,4096,|cx|{input.close(cx)?;Ok(())}).unwrap()}assert!(input.empty());caller.retire_owned(args,grant);caller.finish();
}

#[test]
fn borrowed_arguments_keep_pick_fields_and_enforce_injected_limit(){
 let mut args=DslValue::object([("payload".into(),DslValue::String("abc".into())),("name".into(),DslValue::String("thing.gltf".into())),("mode".into(),DslValue::String("add".into())),("pickSequence".into(),DslValue::String("42".into())),("index".into(),DslValue::uint(0)),("total".into(),DslValue::uint(1))]);
 let original=args.get("payload").unwrap().as_str().unwrap().as_ptr();let mut input=CommandInput::new(2,8);let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();
 let mut refused=false;for _ in 0..1000{match caller.work_turn(grant,4096,|cx|input.receive(&mut args,cx)){Ok(false)=>{},Ok(true)=>panic!("oversized payload was accepted"),Err(error)=>{refused=true;caller.retire_owned(error,grant);break}}}assert!(refused);assert_eq!(args.get("payload").unwrap().as_str().unwrap(),"abc");assert_eq!(args.get("payload").unwrap().as_str().unwrap().as_ptr(),original);assert_eq!(input.counts(&args).unwrap(),(0,1));assert_eq!(input.name(&args).unwrap(),"thing.gltf");let key=input.key(&args).unwrap();assert_eq!(key.mode,Some("add"));assert_eq!(key.sequence,Some("42"));
 let other=args.clone();assert!(input.counts(&other).is_err());caller.retire_owned(other,grant);for _ in 0..10_000{if input.empty(){break}caller.turn(grant,|cx|{input.close(cx)?;Ok(())}).unwrap()}assert!(input.empty());caller.retire_owned(args,grant);caller.finish();
}
