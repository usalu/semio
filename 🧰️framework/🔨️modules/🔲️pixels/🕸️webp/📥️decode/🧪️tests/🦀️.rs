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
fn drive(job:&mut WebpDecodeJob)->Result<(),DecodeError>{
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
  let mut job=WebpDecodeJob::new(input(row)).ok().unwrap();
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
  let error=match WebpDecodeJob::new(input(row)){Ok(mut job)=>drive(&mut job).unwrap_err(),Err((error,_))=>error};
  let(DecodeError::Invalid(message)|DecodeError::Unsupported(message))=error else{panic!("{}: {error:?}",row["name"])};
  assert_eq!(message,row["message"].as_str().unwrap(),"{}",row["name"]);
 }
}

#[test]
fn cancellation_stops_the_decode_and_keeps_it_stopped(){
 let mut job=WebpDecodeJob::new(input(&law()["cases"][0])).ok().unwrap();
 effect::with_effect(grant(),FUEL,&mut None,|effect|job.advance(effect)).unwrap();
 job.cancel();
 assert_eq!(effect::with_effect(grant(),FUEL,&mut None,|effect|job.advance(effect)).unwrap_err(),DecodeError::Cancelled);
 assert_eq!(job.result().unwrap_err(),DecodeError::Cancelled);
}

#[test]
fn the_riff_boundary_contains_frame_and_metadata_reads(){
 let mut outside=input(&law()["cases"][0]);
 outside.data[4..8].copy_from_slice(&4u32.to_le_bytes());
 let mut job=WebpDecodeJob::new(outside).ok().unwrap();
 assert_eq!(drive(&mut job),Err(TRUNCATED));
 let mut odd=b"RIFF\x0e\0\0\0WEBPEXIF\x01\0\0\0x\0".to_vec();
 assert_eq!(exif_orientation_block(&odd),Some(b"x".as_slice()));
 odd[4..8].copy_from_slice(&13u32.to_le_bytes());
 assert_eq!(exif_orientation_block(&odd),None);
}

#[test]
fn exif_chunk_cursor_is_bounded_and_matches_sharp_inputs(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/exif.json")).unwrap();
 for row in fixture["rows"].as_array().unwrap(){
  let data:Vec<u8>=serde_json::from_value(row["data"].clone()).unwrap();let expected=exif_orientation_block(&data).unwrap();let mut cursor=WebpExifChunks::default();
  for _ in 0..data.len()+64{let(done,read)=cursor.step(&data);assert!(read<=1);if done{break}}
  assert!(cursor.done());let(start,end)=cursor.range().unwrap();assert_eq!(&data[start..end],expected);
  let mut shortened=data.clone();let last=start-14;shortened[4..8].copy_from_slice(&((last-8) as u32).to_le_bytes());let mut denied=WebpExifChunks::default();for _ in 0..shortened.len()+64{if denied.step(&shortened).0{break}}assert!(denied.done());assert!(denied.range().is_none());
 }
}
