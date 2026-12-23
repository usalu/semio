//! 🧪️ 16-bit TIFF pages of the colour fixture, whose pixels come from `pngjs` and whose samples libtiff reads alike.
use super::super::*;
use semio_framework_io_base64::base64_standard_decode;
use semio_framework_value::RetainedCloneGrant;
#[path="../../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;

#[test]
fn sixteen_bit_samples_round_to_the_third_party_pixels(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../../🌈️colour/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let grant=RetainedCloneGrant{maximum_items:256,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:64};
 for row in law["deep"].as_array().unwrap().iter().filter(|row|row["name"].as_str().unwrap().starts_with("tiff")){
  let data=base64_standard_decode(row["file"].as_str().unwrap()).unwrap();
  let mut job=TiffDecodeJob::new(DecodeInput{data,max_pixels:1<<24,max_bytes:1<<26}).ok().unwrap();
  for _ in 0..10_000{
   if effect::with_effect(grant,4096,&mut None,|effect|job.advance(effect)).unwrap().0.done{break}
  }
  let expected:Vec<u8>=row["rgba"].as_array().unwrap().iter().map(|byte|byte.as_u64().unwrap() as u8).collect();
  assert_eq!(job.result().unwrap().pixels,expected,"{}",row["name"]);
 }
}
