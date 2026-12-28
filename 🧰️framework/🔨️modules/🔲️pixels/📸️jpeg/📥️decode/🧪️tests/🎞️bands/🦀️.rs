//! 🧪️ Banded JPEG decoding yields the samples of the whole decoding from buffers of one MCU row.
use super::*;

fn bands()->serde_json::Value{serde_json::from_str(crate::text("📸️jpeg/📥️decode/🧪️tests/🎞️bands/🧫️fixtures/🔣️.json")).unwrap()}
fn width(row:&serde_json::Value)->usize{row["width"].as_u64().unwrap()as usize}
/// 🎞️ Drives one banded decoder to its end; returns the rows and the bytes its turns reported as retained.
fn drive(input:JpegDecodeInput,width:usize,denominator:usize,items:usize)->Result<(Vec<u8>,usize),JpegDecodeError>{
 let width=width.div_ceil(denominator);
 let mut decoder=job(input);let outcome=(||{decoder.reduce(denominator)?;decoder.banded()?;let(mut rows,mut capacity,mut next)=(Vec::new(),0,0);
 for _ in 0..1000000{
  let funded=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:decoder.next_copy_byte_demand().max(32)*items,maximum_capacity_bytes:decoder.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:1};
  let(result,physical)=advance(&mut decoder,funded);let(progress,receipt)=result?;assert!(receipt.fits(funded));assert_eq!(physical,(receipt.retained_capacity_bytes,0));capacity+=receipt.retained_capacity_bytes;
  if let Some((top,pixels))=decoder.band(){assert_eq!(top,next);next+=pixels.len()/4/width;rows.extend_from_slice(pixels);decoder.resume()?;continue}
  if progress.done{assert!(decoder.result().is_err());return Ok((rows,capacity))}
 }
 panic!("banded JPEG decoding did not end")
 })();drain(decoder);outcome
}
#[test]
fn jpeg_bands_are_the_whole_picture(){
 for row in bands()["cases"].as_array().unwrap(){
  for denominator in [1,2,8]{for items in [1,4096]{
   let mut whole=job(request(row));whole.reduce(denominator).unwrap();
   for _ in 0..1000000{let funded=grant(&whole);if advance(&mut whole,funded).0.unwrap().0.done{break}}
   let(rows,_)=drive(request(row),width(row),denominator,items).unwrap();assert_eq!(rows,whole.result().unwrap().pixels,"{} at 1/{denominator}",row["name"]);drain(whole);
  }}
  let reference=image::load_from_memory_with_format(&request(row).data,image::ImageFormat::Jpeg).unwrap().into_rgba8();
  let(rows,_)=drive(request(row),width(row),1,4096).unwrap();assert_eq!(rows.len(),reference.as_raw().len());assert!(rows.iter().zip(reference.as_raw()).all(|(actual,expected)|u64::from(actual.abs_diff(*expected))<=row["oracleTolerance"].as_u64().unwrap()),"{}",row["name"]);
 }
}
#[test]
fn jpeg_bands_use_buffers_that_do_not_grow_with_the_height(){
 let gray=|height:u32|{let mut data=Vec::new();image::codecs::jpeg::JpegEncoder::new(&mut data).encode_image(&image::RgbImage::from_pixel(64,height,image::Rgb([128;3]))).unwrap();JpegDecodeInput{data,max_pixels:16777216,max_bytes:67108864,max_segments:65536,max_working_bytes:536870912}};
 assert_eq!(drive(gray(64),64,1,4096).unwrap().1,drive(gray(1024),64,1,4096).unwrap().1);
}
#[test]
fn jpeg_bands_refuse_a_progressive_picture(){
 let input=request(&serde_json::json!({"base64":bands()["progressive"]}));
 assert!(matches!(drive(input,23,1,4096),Err(JpegDecodeError::Unsupported(_))));
}
