//! 🧪️ Original glTF payload intake preserves and retires funded owners.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

fn close(intake:&mut PayloadIntake,caller:&mut OriginalWorkFixture){
 let grant=OriginalWorkFixture::stock();
 for _ in 0..10000{if intake.empty(){break}caller.work_turn(grant,4096,|cx|{intake.close(cx)?;Ok(())}).unwrap()}
 assert!(intake.empty());
}

#[test]
fn neutral_cases_withdraw_only_when_funded_and_handoff_bytes(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("fixture.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap(){
  let mut payload=case["payload"].as_str().unwrap().to_owned();let pointer=payload.as_ptr();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut intake=PayloadIntake::new(1024,1024);
  caller.work_turn(grant,0,|cx|{assert!(!intake.receive(&mut payload,cx)?);Ok(())}).unwrap();assert_eq!(payload.as_ptr(),pointer);
  for _ in 0..1000{if intake.withdrawn(){break}caller.work_turn(grant,4096,|cx|{intake.receive(&mut payload,cx)?;Ok(())}).unwrap()}
  assert!(intake.withdrawn());assert!(payload.is_empty());if case["name"]!="raw"{assert_eq!(intake.source().unwrap().as_ptr(),pointer)}
  for _ in 0..1000{if intake.ready(){break}caller.work_turn(grant,4096,|cx|{intake.advance(cx)?;Ok(())}).unwrap()}
  caller.work_turn(grant,0,|cx|{assert!(!intake.handoff(cx)?);Ok(())}).unwrap();assert!(intake.output_mut().is_none());
  for _ in 0..1000{if intake.output_mut().is_some(){break}caller.work_turn(grant,4096,|cx|{intake.handoff(cx)?;Ok(())}).unwrap()}let mut output=intake.output_mut().unwrap().take();
  let expected:Vec<u8>=case["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();assert_eq!(output.as_ref(),Some(&expected));if case["name"]=="raw"{assert_eq!(output.as_ref().unwrap().as_ptr(),pointer)}
  caller.retire_owned(output.take().unwrap(),grant);close(&mut intake,&mut caller);caller.finish();
 }
}

#[test]
fn cap_and_invalid_input_are_refused_and_retired(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("fixture.json")).unwrap();
 for (key,cap) in [("limited",2),("invalid",1024)]{
  let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut intake=PayloadIntake::new(1024,cap);let mut payload=fixture[key].as_str().unwrap().to_owned();
  for _ in 0..1000{if intake.withdrawn(){break}caller.work_turn(grant,4096,|cx|{intake.receive(&mut payload,cx)?;Ok(())}).unwrap()}
  let mut refused=false;for _ in 0..1000{if caller.work_turn(grant,4096,|cx|{intake.advance(cx)?;Ok(())}).is_err(){refused=true;break}}assert!(refused);assert!(!intake.ready());close(&mut intake,&mut caller);caller.finish();
 }
}

#[test]
fn header_scan_yields_and_resumes_after_denied_withdrawal(){
 let mut payload=format!("data:{};base64,QUJD","x".repeat(20000));let pointer=payload.as_ptr();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut intake=PayloadIntake::new(1024,1024);
 caller.work_turn(grant,64,|cx|{assert!(!intake.receive(&mut payload,cx)?);Ok(())}).unwrap();assert_eq!(payload.as_ptr(),pointer);assert!(!intake.withdrawn());
 let mut denied=grant;denied.maximum_items=0;for _ in 0..1000{if intake.offset.is_some(){break}caller.work_turn(denied,64,|cx|{assert!(!intake.receive(&mut payload,cx)?);Ok(())}).unwrap()}assert!(intake.offset.is_some());assert_eq!(payload.as_ptr(),pointer);
 for _ in 0..1000{if intake.withdrawn(){break}caller.work_turn(grant,4096,|cx|{intake.receive(&mut payload,cx)?;Ok(())}).unwrap()}assert!(intake.withdrawn());assert_eq!(intake.source().unwrap().as_ptr(),pointer);close(&mut intake,&mut caller);caller.finish();
}

#[test]
fn cancellation_stops_header_scan_without_withdrawing_the_command(){
 let mut payload=format!("data:{};base64,QUJD","x".repeat(20000));let pointer=payload.as_ptr();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut intake=PayloadIntake::new(1024,1024);
 caller.work_turn(grant,64,|cx|{intake.receive(&mut payload,cx)?;Ok(())}).unwrap();let position=intake.scan;
 {let future=caller.cancel().cancel();let mut future=std::pin::pin!(future);assert!(std::future::Future::poll(future.as_mut(),&mut std::task::Context::from_waker(std::task::Waker::noop())).is_ready());}
 assert!(caller.work_turn(grant,64,|cx|{intake.receive(&mut payload,cx)?;Ok(())}).is_err());assert_eq!(intake.scan,position);assert_eq!(payload.as_ptr(),pointer);assert!(!intake.withdrawn());assert!(intake.empty());caller.finish();
}

thread_local!{static CLOCK_READS:std::cell::Cell<usize>=const{std::cell::Cell::new(usize::MAX)};static CLOCK_TICK:std::cell::Cell<u64>=const{std::cell::Cell::new(1)};}
fn expiring_clock()->Option<u64>{CLOCK_READS.with(|left|match left.get(){0=>{left.set(usize::MAX);None}n=>{if n!=usize::MAX{left.set(n-1)}Some(CLOCK_TICK.with(|tick|{tick.set(tick.get()+1000);tick.get()}))}})}

#[test]
fn interrupted_candidate_is_hidden_until_its_construction_settles(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("settlement.json")).unwrap();let mut witnessed_source=false;let mut witnessed_handoff=false;
 for cut in 0..=fixture["maxClockCut"].as_u64().unwrap() as usize{
  CLOCK_READS.with(|n|n.set(usize::MAX));let grant=OriginalWorkFixture::stock();let mut caller=OriginalWorkFixture::with_source(semio_framework_job::OperationId(9000+cut as u64),semio_framework_job::Generation(2),grant,expiring_clock,1<<40,100000);let mut intake=PayloadIntake::new(1024,1024);let mut payload=fixture["encoded"].as_str().unwrap().to_owned();let pointer=payload.as_ptr();
  CLOCK_READS.with(|n|n.set(cut));let first=caller.work_turn(grant,4096,|cx|intake.receive(&mut payload,cx));CLOCK_READS.with(|n|n.set(usize::MAX));let _=first.unwrap();
  if intake.source().is_some()&&!intake.withdrawn(){witnessed_source=true;assert_eq!(intake.source().unwrap().as_ptr(),pointer);assert!(!intake.ready());let mut denied=grant;denied.maximum_items=0;caller.work_turn(denied,4096,|cx|{assert!(!intake.receive(&mut payload,cx)?);Ok(())}).unwrap();assert!(!intake.withdrawn());}
  for _ in 0..1000{if intake.withdrawn(){break}caller.work_turn(grant,4096,|cx|{intake.receive(&mut payload,cx)?;Ok(())}).unwrap()}assert!(intake.withdrawn());for _ in 0..1000{if intake.ready(){break}caller.work_turn(grant,4096,|cx|{intake.advance(cx)?;Ok(())}).unwrap()}assert!(intake.ready());
  CLOCK_READS.with(|n|n.set(cut));let first=caller.work_turn(grant,4096,|cx|intake.handoff(cx));CLOCK_READS.with(|n|n.set(usize::MAX));let _=first.unwrap();
  if intake.handoff_candidate.is_some()&&!intake.handed{witnessed_handoff=true;assert!(intake.output_mut().is_none());let mut denied=grant;denied.maximum_items=0;caller.work_turn(denied,4096,|cx|{assert!(!intake.handoff(cx)?);Ok(())}).unwrap();assert!(intake.output_mut().is_none());}
  for _ in 0..1000{if intake.output_mut().is_some(){break}caller.work_turn(grant,4096,|cx|{intake.handoff(cx)?;Ok(())}).unwrap()}let output=intake.output_mut().unwrap().take().unwrap();let expected:Vec<u8>=fixture["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();assert_eq!(output,expected);caller.retire_owned(output,grant);close(&mut intake,&mut caller);caller.finish();
 }
 assert!(witnessed_source,"clock sweep must retain an unconfirmed original source");assert!(witnessed_handoff,"clock sweep must retain an unconfirmed handoff");
}

#[test]
fn file_command_withdraws_original_payload_without_cloning(){
 use semio_framework_value::DslValue;use semio_plugin::ArtifactEditor;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("fixture.json")).unwrap();let payload=fixture["cases"][0]["payload"].as_str().unwrap().to_owned();let pointer=payload.as_ptr();let mut args=Some(DslValue::object([("payload".to_owned(),DslValue::String(payload))]));let mut fault=None;
 let command=<super::super::GltfAnyEditor as ArtifactEditor>::command_from_action("gltfImportFiles",&mut args,&mut fault).unwrap();assert!(args.is_none());let super::super::GltfAnyEditCommand::Run{args,..}=command else{panic!("file command")};assert_eq!(args.get("payload").and_then(DslValue::as_str).unwrap().as_ptr(),pointer);
}
