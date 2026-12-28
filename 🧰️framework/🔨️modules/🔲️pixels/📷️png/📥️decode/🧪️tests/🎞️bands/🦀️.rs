//! 🧪️ The scanline decoder yields, row by row, what an independent decoder reads from the whole PNG.
use semio_framework_io_base64::base64_standard_decode;
use semio_framework_pixels::{PngScanlineDecoder,PngScanlineStep};

fn fixture()->serde_json::Value{serde_json::from_str(crate::text("📷️png/📥️decode/🧪️tests/🎞️bands/🧫️fixtures/🔣️.json")).unwrap()}

#[test]
fn png_rows_are_the_whole_picture(){
 for row in fixture()["cases"].as_array().unwrap(){
  let data=base64_standard_decode(row["base64"].as_str().unwrap()).unwrap();let reference=image::load_from_memory_with_format(&data,image::ImageFormat::Png).unwrap().into_rgba8();
  let mut decoder=PngScanlineDecoder::from_vec(data).unwrap();let mut rows=Vec::new();
  loop{match decoder.step(64).unwrap(){PngScanlineStep::Pending=>{},PngScanlineStep::Row(pixels)=>{assert_eq!(pixels.len(),reference.width()as usize*4);rows.extend_from_slice(&pixels)},PngScanlineStep::Done=>break}}
  let tolerance=u8::from(row["name"]=="sixteen-bit");assert_eq!(rows.len(),reference.as_raw().len());assert!(rows.iter().zip(reference.as_raw()).all(|(actual,expected)|actual.abs_diff(*expected)<=tolerance),"{}",row["name"]);
 }
}
