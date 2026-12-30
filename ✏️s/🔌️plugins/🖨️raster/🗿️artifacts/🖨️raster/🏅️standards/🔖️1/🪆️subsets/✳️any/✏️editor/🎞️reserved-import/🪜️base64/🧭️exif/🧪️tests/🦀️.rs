//! 🧪️ Incremental TIFF results agree with the existing parser on neutral PNG fixtures.
use super::*;
#[test]
fn incremental_exif_matches_parser_and_uses_one_byte_per_step() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🎨️colour/🧪️tests/png-orientation.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap() {
  let data=semio_framework_io_base64::base64_standard_decode(row["file"].as_str().unwrap()).unwrap();let mut at=8;let mut block=&[][..];
  while at+12<=data.len() {let len=u32::from_be_bytes(data[at..at+4].try_into().unwrap()) as usize;let end=at+8+len;if end+4>data.len(){break}if &data[at+4..at+8]==b"eXIf" {block=&data[at+8..end];break}at=end+4;}
  let expected=super::super::tiff_orientation(block).unwrap_or_default();let mut scan=ExifScan::default();let mut steps=0;loop {let(done,bytes)=scan.step(block);assert!(bytes<=1);steps+=1;assert!(steps<=block.len()+1);if done{break}}assert_eq!(scan.orientation(),expected);
 }
}
