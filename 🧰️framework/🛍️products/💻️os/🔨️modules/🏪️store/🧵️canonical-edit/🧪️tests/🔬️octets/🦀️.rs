//! 🧪️ Indexed canonical octet arrays preserve JSON and bounded work.
use super::*;

#[test]
fn canonical_octet_array_batches_match_serde_and_preserve_small_windows(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let seed:Vec<u8>=serde_json::from_value(fixture["values"].clone()).unwrap();assert_eq!(serde_json::to_string(&seed).unwrap(),fixture["canonical"].as_str().unwrap());let values:Vec<u8>=seed.into_iter().cycle().take(4096).collect();
 let expected=serde_json::to_vec(&values).unwrap();let source=ArtifactCanonicalTreeSource::view(&values);
 for width in [1,2,7,64]{let mut cursor=ArtifactCanonicalJsonCursor::default();let mut output=vec![0;width];let mut actual=Vec::new();let mut turns=0;
  while !cursor.is_complete(){let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:64};let step=cursor.encode_chunk_admitted(source,&mut output,grant).unwrap();assert!(step.ownership.progress().fits(grant));actual.extend_from_slice(&output[..step.written_bytes]);turns+=1;assert!(turns<100_000);}
  assert_eq!(actual,expected);if width==64{assert!(turns<4096,"{turns} turns for {} octets",values.len());}
 }
}
