//! 🧪️ Natural single-file parity examples.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::{decode_glb,parse_gltf_document};

#[test]
fn neutral_single_file_cases_match_the_model(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("fixture.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap(){
  let input=if let Some(source)=case["source"].as_str(){source.as_bytes().to_vec()}else{case["source_bytes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect()};
  let snapshot=if case["kind"]=="glb"{decode_glb(&input)}else{parse_gltf_document(&input)}.unwrap();
  let expected:Vec<Vec<u8>>=case["buffers"].as_array().unwrap().iter().map(|row|row.as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect()).collect();
  assert_eq!(snapshot.buffers,expected,"{}",case["name"]);
 }
}

#[test]
fn controlled_natural_decoding_matches_neutral_examples(){
 use super::*;use semio_plugin::artifact_app_laws::OriginalWorkFixture;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("fixture.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap(){
  let input=if let Some(source)=case["source"].as_str(){source.as_bytes().to_vec()}else{case["source_bytes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect()};
  let expected:Vec<Vec<u8>>=case["buffers"].as_array().unwrap().iter().map(|row|row.as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect()).collect();
  let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut decoder=NaturalDecoder::new(input);let mut output=None;
  for _ in 0..100000{caller.work_turn(grant,4096,|cx|{if let NaturalFileDecodeStep::Complete{snapshot,..}=decoder.advance_inner(cx)?{output=Some(snapshot)}Ok(())}).unwrap();if output.is_some(){break}}
  let snapshot=output.expect("natural output");assert_eq!(snapshot.buffers,expected);decoder.begin_close();for _ in 0..100000{if decoder.empty(){break}caller.turn(grant,|cx|{decoder.close_original_step(cx)?;Ok(())}).unwrap()}assert!(decoder.empty());caller.retire_owned(snapshot,grant);caller.finish();
 }
}

#[test]
fn natural_cancellation_retires_original_input(){use super::*;use semio_plugin::artifact_app_laws::OriginalWorkFixture;let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut decoder=NaturalDecoder::new(vec![b' ';16384]);caller.work_turn(grant,4096,|cx|{decoder.advance_inner(cx)?;Ok(())}).unwrap();caller.cancel().cancel_now();decoder.begin_close();for _ in 0..100000{if decoder.empty(){break}caller.turn(grant,|cx|{decoder.close_original_step(cx)?;Ok(())}).unwrap()}assert!(decoder.empty());caller.finish();}

#[test]
fn split_grants_hide_candidates_until_funded_handoff_and_match_synchronous_snapshots(){
 use super::*;use semio_plugin::artifact_app_laws::OriginalWorkFixture;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("fixture.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap(){
  let input=if let Some(source)=case["source"].as_str(){source.as_bytes().to_vec()}else{case["source_bytes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect()};
  let expected=if case["kind"]=="glb"{decode_glb(&input)}else{parse_gltf_document(&input)}.unwrap();
  let mut decoder=NaturalDecoder::new(input);let mut caller=OriginalWorkFixture::new();let full=OriginalWorkFixture::stock();let mut denied=full;denied.maximum_items=0;let mut denied_copy=full;denied_copy.maximum_copy_bytes=0;let mut output=None;
  for _ in 0..100000{
   let before=(decoder.directory_ready,decoder.staged,decoder.done,decoder.work.assembled_snapshot().is_some());
   for limited in [denied,denied_copy]{caller.work_turn(limited,4096,|cx|{assert!(!matches!(decoder.advance_inner(cx)?,NaturalFileDecodeStep::Complete{..}));Ok(())}).unwrap();
    assert_eq!((decoder.directory_ready,decoder.staged,decoder.done,decoder.work.assembled_snapshot().is_some()),before);assert!(output.is_none());}
   caller.work_turn(full,4096,|cx|{if let NaturalFileDecodeStep::Complete{snapshot,..}=decoder.advance_inner(cx)?{output=Some(snapshot)}Ok(())}).unwrap();
   if output.is_some(){break}
  }
  let actual=output.expect("funded natural output");assert_eq!(actual,expected,"{}",case["name"]);decoder.begin_close();for _ in 0..100000{if decoder.empty(){break}caller.turn(full,|cx|{decoder.close_original_step(cx)?;Ok(())}).unwrap()}assert!(decoder.empty());caller.retire_owned(actual,full);caller.finish();
 }
}

#[test]
fn cancellation_at_each_early_custody_boundary_retires_originals(){
 use super::*;use semio_plugin::artifact_app_laws::OriginalWorkFixture;
 for boundary in 0..4{
  let input=br#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":3,"uri":"data:;base64,AQID"}]}"#.to_vec();let mut decoder=NaturalDecoder::new(input);let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();
  for _ in 0..100000{let reached=match boundary{0=>true,1=>decoder.directory_ready,2=>decoder.staged,_=>decoder.work.document().is_some()};if reached{break}caller.work_turn(grant,4096,|cx|{assert!(!matches!(decoder.advance_inner(cx)?,NaturalFileDecodeStep::Complete{..}));Ok(())}).unwrap()}
  assert!(match boundary{0=>true,1=>decoder.directory_ready,2=>decoder.staged,_=>decoder.work.document().is_some()});caller.cancel().cancel_now();caller.work_turn(grant,4096,|cx|{assert!(matches!(decoder.advance_inner(cx)?,NaturalFileDecodeStep::Yield));Ok(())}).unwrap();decoder.begin_close();for _ in 0..100000{if decoder.empty(){break}caller.turn(grant,|cx|{decoder.close_original_step(cx)?;Ok(())}).unwrap()}assert!(decoder.empty());caller.finish();
 }
}
