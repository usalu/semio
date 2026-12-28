//! 🧪️ Metadata copies and file-pair construction use original funded admissions.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
#[test]
fn captures_first_file_metadata_and_builds_the_original_file_owner(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🗃️pending/🧪️tests/pick.json")).unwrap();let key=PickKey{sequence:fixture["sequence"].as_str(),mode:fixture["mode"].as_str(),id:None,slot:None};let name=fixture["files"][0]["name"].as_str().unwrap();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut capture=Metadata::default();
 caller.work_turn(grant,0,|cx|{assert!(!capture.capture(0,name,key,cx)?);Ok(())}).unwrap();for _ in 0..1000{if capture.captured(){break}caller.work_turn(grant,4096,|cx|{capture.capture(0,name,key,cx)?;Ok(())}).unwrap()}assert!(capture.captured());for _ in 0..1000{if capture.start_ready(){break}caller.work_turn(grant,4096,|cx|{capture.build_start(2,1024,4096,cx)?;Ok(())}).unwrap()}assert_eq!(capture.start_mut().unwrap().as_ref().unwrap().total,2);
 let mut bytes=Some(vec![0,1,2,255]);let pointer=bytes.as_ref().unwrap().as_ptr();for _ in 0..1000{if capture.file_ready(){break}caller.work_turn(grant,4096,|cx|{capture.build_file(&mut bytes,cx)?;Ok(())}).unwrap()}assert!(bytes.is_none());assert_eq!(capture.file_mut().unwrap().as_ref().unwrap().1.as_ptr(),pointer);caller.retire_owned(capture,grant);caller.finish();
}
