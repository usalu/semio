//! 🔤️ Serde independently checks borrowed native text and exact cursor grants.
use super::*;
use semio_framework_value::{paged::PagedUtf8, retained_clone::{RetainedCloneGrant, RetainedCloneProgress}};
fn grant(copy:usize)->RetainedCloneGrant {RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1}}
fn close(cursor:&mut ArtifactCanonicalJsonTextCursor<'_>) {
cursor.begin_close();
let demand=cursor.next_demand();
let (step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cursor.close_step(grant(demand.copy_bytes)).unwrap());
assert!(step.progress().fits(grant(demand.copy_bytes)));
assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
assert!(cursor.terminal_is_empty());
}
#[test]
fn canonical_native_paged_text_cursor_matches_serde_and_exact_granted_cancellation() {crate::warm();
let fixture:serde_json::Value=serde_json::from_str(crate::text("🛫️encode/🔤️text/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
for row in fixture["cases"].as_array().unwrap() {
for field in ["keyChunks","valueChunks"] {
let text:String=row[field].as_array().unwrap().iter().map(|value|value.as_str().unwrap()).collect();
let expected=serde_json::to_vec(&text).unwrap();
let native=PagedUtf8::<{usize::MAX}>::from(text);
for maximum in fixture["copyGrants"].as_array().unwrap() {
let maximum=maximum.as_u64().unwrap() as usize;
for stop in [0,1,3,17,129,usize::MAX] {
let original=ArtifactCanonicalJsonText::Native(&native);
let birth=ArtifactCanonicalJsonTextCursor::constructor_demand();
let (refusal,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ArtifactCanonicalJsonTextCursor::admit(original,grant(birth.copy_bytes-1)));
assert!(refusal.is_err());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
let (admitted,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ArtifactCanonicalJsonTextCursor::admit(original,grant(birth.copy_bytes)));
let (mut cursor,receipt)=admitted.unwrap();assert!(receipt.fits(grant(birth.copy_bytes)));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
let mut byte=[0];let zero=RetainedCloneGrant{maximum_items:0,..grant(maximum)};
let (blocked,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cursor.advance(&mut byte,zero).unwrap());
assert_eq!(blocked.step.progress(),RetainedCloneProgress::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
let mut output=Vec::new();
for turn in 0..100_000 {
if cursor.is_complete()||turn==stop {break;}
let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cursor.advance(&mut byte,grant(maximum)).unwrap());
assert!(result.step.progress().fits(grant(maximum)));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
output.extend_from_slice(&byte[..result.written_bytes]);
}
assert_eq!(output,expected[..output.len()]);
if stop==usize::MAX {assert!(cursor.is_complete());assert_eq!(output,expected);}
close(&mut cursor);
let (_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(cursor));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
}
}
}
}
}

fn octet_text(source:crate::ArtifactCanonicalOctetSource<'_>)->String {
let (mut cursor,_)=ArtifactCanonicalJsonTextCursor::admit(ArtifactCanonicalJsonText::Octets(source),grant(usize::MAX)).unwrap();
let (mut text,mut buffer)=(Vec::new(),[0u8;8]);
while !cursor.is_complete() {let step=cursor.advance(&mut buffer,RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1}).unwrap();text.extend_from_slice(&buffer[..step.written_bytes]);}
close(&mut cursor);
String::from_utf8(text).unwrap()
}
#[test]
fn canonical_octet_text_cursor_matches_the_base64_crate_for_slices_and_paged_sources() {
use base64::Engine;
for length in (0..=40).chain([255,256,257,1000,4097]) {
let bytes:Vec<u8>=(0..length).map(|index|(index*37+11) as u8).collect();
let expected=format!("\"{}\"",base64::engine::general_purpose::STANDARD.encode(&bytes));
assert_eq!(octet_text(crate::ArtifactCanonicalOctetSource::Slice(&bytes)),expected,"slice {length}");
assert_eq!(octet_text(crate::ArtifactCanonicalOctetSource::Source(&bytes)),expected,"source {length}");
}
}

#[test]
fn canonical_prefixed_octets_match_neutral_json_and_independent_base64() {
 use base64::Engine;
 let fixture: serde_json::Value = serde_json::from_str(crate::text("🛫️encode/🔤️text/🧪️tests/🧫️fixtures/prefixed-octets.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap() {
  let prefix = row["prefix"].as_str().unwrap();
  let bytes: Vec<u8> = serde_json::from_value(row["bytes"].clone()).unwrap();
  let expected = row["json"].as_str().unwrap();
  let independent = format!("{}{}", prefix, base64::engine::general_purpose::STANDARD.encode(&bytes));
  assert_eq!(serde_json::to_string(&independent).unwrap(), expected);
  for source in [crate::ArtifactCanonicalOctetSource::Slice(&bytes), crate::ArtifactCanonicalOctetSource::Source(&bytes)] {
  for width in [1, 2, 7] {
   let text = ArtifactCanonicalJsonText::PrefixedOctets { prefix, source };
   let (mut cursor, _) = ArtifactCanonicalJsonTextCursor::admit(text, grant(usize::MAX)).unwrap();
   let mut output = Vec::new();
   let mut page = vec![0; width];
   let blocked = cursor.advance(&mut page, grant(0)).unwrap();
   assert_eq!(blocked.written_bytes, 0);
   assert_eq!(blocked.step.progress(), RetainedCloneProgress::default());
   for _ in 0..10000 {
    if cursor.is_complete() { break; }
    let step = cursor.advance(&mut page, grant(usize::MAX)).unwrap();
    output.extend_from_slice(&page[..step.written_bytes]);
   }
   assert!(cursor.is_complete());
   assert_eq!(output, expected.as_bytes());
   close(&mut cursor);
  }
  }
 }
}

#[test]
fn canonical_octets_refuse_short_source_reads() {
 struct Short;
 impl semio_framework_value::ByteReadSource for Short {
  fn byte_len(&self) -> usize { 3 }
  fn byte_at(&self, index: usize) -> Option<u8> { [1, 2, 3].get(index).copied() }
  fn read_bytes(&self, _: usize, output: &mut [u8]) -> usize { if output.is_empty() { 0 } else { output[0] = 1; 1 } }
 }
 let source = Short;
 for text in [ArtifactCanonicalJsonText::Octets(crate::ArtifactCanonicalOctetSource::Source(&source)), ArtifactCanonicalJsonText::PrefixedOctets { prefix: "", source: crate::ArtifactCanonicalOctetSource::Source(&source) }] {
  assert!(text.next_byte(&mut 0, &mut 0).is_err());
 }
}
