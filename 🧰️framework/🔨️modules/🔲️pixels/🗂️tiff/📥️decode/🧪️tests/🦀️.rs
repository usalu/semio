//! 🧪️ The decode fixtures, whose pixels come from a third-party decoder, driven through bounded turns.
use super::*;
use semio_framework_io_base64::base64_standard_decode;
use semio_framework_value::RetainedCloneGrant;
#[path="../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;

const FUEL:u64=4096;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:256,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:64}}
fn law()->serde_json::Value{serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()}
fn input(row:&serde_json::Value)->DecodeInput{DecodeInput{data:base64_standard_decode(row["base64"].as_str().unwrap()).unwrap(),max_pixels:1<<24,max_bytes:1<<26}}
fn drive(job:&mut TiffDecodeJob)->Result<(),DecodeError>{
 for _ in 0..1_000_000{
  let before=job.progress().work;
  let(progress,receipt)=effect::with_effect(grant(),FUEL,&mut None,|effect|job.advance(effect))?;
  assert!(receipt.fits(grant()));assert!(progress.work-before<=FUEL);assert!(progress.done||progress.work>before,"the decode stalled");
  if progress.done{return Ok(())}
 }
 panic!("the decode did not finish")
}

#[test]
fn every_fixture_matches_the_third_party_pixels(){
 for row in law()["cases"].as_array().unwrap(){
  let mut job=TiffDecodeJob::new(input(row)).ok().unwrap();
  drive(&mut job).unwrap_or_else(|error|panic!("{}: {error:?}",row["name"]));
  let(image,receipt)=effect::with_effect(grant(),FUEL,&mut None,|effect|job.take_result(effect)).unwrap().unwrap();
  assert!(receipt.fits(grant()));
  assert_eq!((u64::from(image.width),u64::from(image.height)),(row["width"].as_u64().unwrap(),row["height"].as_u64().unwrap()),"{}",row["name"]);
  assert_eq!(u64::from(job.color_type()),row["colorType"].as_u64().unwrap(),"{}",row["name"]);
  let expected=base64_standard_decode(row["rgba"].as_str().unwrap()).unwrap();
  assert_eq!(image.pixels.iter().zip(&expected).position(|(actual,expected)|actual!=expected),None,"{}",row["name"]);
  assert_eq!(image.pixels.len(),expected.len(),"{}",row["name"]);
 }
}

#[test]
fn every_refusal_names_what_is_unsupported_in_both_languages(){
 for row in law()["refused"].as_array().unwrap(){
  let error=match TiffDecodeJob::new(input(row)){Ok(mut job)=>drive(&mut job).unwrap_err(),Err((error,_))=>error};
  let(DecodeError::Invalid(message)|DecodeError::Unsupported(message))=error else{panic!("{}: {error:?}",row["name"])};
  assert_eq!(message,row["message"].as_str().unwrap(),"{}",row["name"]);
 }
}

#[test]
fn cancellation_stops_the_decode_and_keeps_it_stopped(){
 let mut job=TiffDecodeJob::new(input(&law()["cases"][0])).ok().unwrap();
 effect::with_effect(grant(),FUEL,&mut None,|effect|job.advance(effect)).unwrap();
 job.cancel();
 assert_eq!(effect::with_effect(grant(),FUEL,&mut None,|effect|job.advance(effect)).unwrap_err(),DecodeError::Cancelled);
 assert_eq!(job.result().unwrap_err(),DecodeError::Cancelled);
}
