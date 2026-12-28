//! 🧪️ Original glTF command intake is metered before decoding.
use super::*;
use semio_framework_value::DslValue;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
#[test]
fn command_yields_then_moves_its_original_payload(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/fixture.json")).unwrap();let payload=fixture["cases"][0]["payload"].as_str().unwrap().to_owned();let pointer=payload.as_ptr();let mut command=GltfAnyEditCommand::Run{tool:"gltfImportFiles".into(),args:DslValue::object([("payload".into(),DslValue::String(payload))])};let mut input=CommandInput::default();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();
 caller.work_turn(grant,0,|cx|{assert!(!input.receive(&mut command,cx)?);Ok(())}).unwrap();let GltfAnyEditCommand::Run{args,..}=&command else{panic!()};assert_eq!(args.get("payload").unwrap().as_str().unwrap().as_ptr(),pointer);
 for _ in 0..1000{if input.withdrawn(){break}caller.work_turn(grant,4096,|cx|{input.receive(&mut command,cx)?;Ok(())}).unwrap()}assert!(input.withdrawn());assert_eq!(input.intake.source().unwrap().as_ptr(),pointer);
 for _ in 0..1000{if input.intake.ready(){break}caller.work_turn(grant,4096,|cx|{input.advance(cx)?;Ok(())}).unwrap()}for _ in 0..1000{if input.output_mut().is_some(){break}caller.work_turn(grant,4096,|cx|{input.handoff(cx)?;Ok(())}).unwrap()}let output=input.output_mut().unwrap().take().unwrap();let expected:Vec<u8>=fixture["cases"][0]["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();assert_eq!(output,expected);caller.retire_owned(output,grant);for _ in 0..10000{if input.empty(){break}caller.work_turn(grant,4096,|cx|{input.close(cx)?;Ok(())}).unwrap()}assert!(input.empty());caller.retire_owned(command,grant);caller.finish();
}
