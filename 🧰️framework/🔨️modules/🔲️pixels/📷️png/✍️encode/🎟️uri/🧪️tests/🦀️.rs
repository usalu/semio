//! 🧪️ Incremental URI vectors from the independent standard Base64 implementation.
use super::*;
#[path="../../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"] mod effect;
#[test]
fn paged_uri_matches_independent_vectors_and_closes(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures.json")).unwrap();
 for case in cases.as_array().unwrap(){
  let input:Vec<u8>=case["input"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
  let mut work=PagedPngUriWork::new(Bytes::try_from_slice(&input).unwrap(),1<<20).ok().unwrap();
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:100};
  let denied=RetainedCloneGrant{maximum_items:0,..grant};
  let before=work.data.as_ref().unwrap().output.len();
  effect::with_effect(denied,1<<20,&mut None,|e|work.advance(4096,e)).unwrap();
  assert_eq!(work.data.as_ref().unwrap().output.len(),before);
  for _ in 0..100_000{if work.output_ready(){break}effect::with_effect(grant,1<<20,&mut None,|e|work.advance(4096,e)).unwrap();}
  assert!(work.output_ready());let actual:Vec<_>=work.data.as_ref().unwrap().output.iter().collect();assert_eq!(actual,case["expected"].as_str().unwrap().as_bytes());
  work.cancel();for _ in 0..100_000{if work.terminal_is_empty(){break}let result=effect::with_effect(grant,1<<20,&mut None,|e|work.close_step(1<<20,e));effect::settled(result).result.unwrap();}assert!(work.terminal_is_empty());
 }
}

#[test]
fn paged_uri_cancellation_closes_partial_pages(){
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:100};
 for stop in [0,1,24,128,4098]{let source=Bytes::try_from_slice(&vec![42;5000]).unwrap();let mut work=PagedPngUriWork::new(source,1<<20).ok().unwrap();for _ in 0..stop{if work.output_ready(){break}effect::with_effect(grant,1<<20,&mut None,|e|work.advance(4096,e)).unwrap();}work.cancel();for _ in 0..100_000{if work.terminal_is_empty(){break}effect::settled(effect::with_effect(grant,1<<20,&mut None,|e|work.close_step(1<<20,e))).result.unwrap();}assert!(work.terminal_is_empty());}
}

#[test]
fn paged_uri_text_borrows_independent_ascii_vectors() {
 use semio_framework_value::paged::Utf8Text;
 let cases:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures.json")).unwrap();
 for case in cases.as_array().unwrap() {
  let expected=case["expected"].as_str().unwrap();
  let uri=PagedPngDataUri{bytes:Bytes::try_from_slice(expected.as_bytes()).unwrap()};
  assert_eq!(uri.text_bytes(),expected.len());
  let mut offset=0;
  for index in 0..uri.text_chunk_count() {
   let chunk=uri.text_chunk(index).unwrap();
   assert_eq!(chunk.as_ptr(),uri.bytes().contiguous_at(offset).unwrap().as_ptr());
   assert_eq!(chunk.as_bytes(),&expected.as_bytes()[offset..offset+chunk.len()]);
   offset+=chunk.len();
  }
  assert_eq!(offset,expected.len());
  assert!(uri.text_chunk(uri.text_chunk_count()).is_none());
 }
}
