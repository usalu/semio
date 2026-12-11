//! 🧪️ Retained encoding grants preserve source custody and match an independent RFC 4648 codec.
use semio_framework_io_base64::{base64_standard_encode,Base64EncodeCursor,Base64EncodeGrant};
use base64::Engine as _;

#[test]
fn encode_cursor_preserves_boundaries_custody_and_cancellation(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/encode-cursor.json")).unwrap();
 for length in fixture["lengths"].as_array().unwrap(){for units in fixture["grants"].as_array().unwrap(){
  let length=length.as_u64().unwrap() as usize;let units=units.as_u64().unwrap() as usize;
  let source:Vec<u8>=(0..length).map(|i|(i*73+length*19) as u8).collect();let expected=base64::engine::general_purpose::STANDARD.encode(&source);assert_eq!(base64_standard_encode(&source),expected);
  let original=source.clone();let pointer=source.as_ptr();let mut cursor=Base64EncodeCursor::new(source,expected.len()).ok().unwrap();assert!(cursor.take_output().is_none());
  if !expected.is_empty(){let denied=cursor.advance(Base64EncodeGrant {work_units:units,copy_bytes:4,capacity_bytes:expected.len()-1}).unwrap();assert_eq!(denied.work_units,0);assert!(cursor.take_output().is_none());}
  let mut turns=0;while !cursor.complete(){let receipt=cursor.advance(Base64EncodeGrant {work_units:units,copy_bytes:4*units,capacity_bytes:expected.len()}).unwrap();assert!(receipt.work_units<=units&&receipt.copied_bytes<=4*units);turns+=1;assert!(turns<=length+2);}
  assert_eq!(cursor.take_output().unwrap(),expected.as_bytes());assert!(cursor.take_output().is_none());let parts=cursor.withdraw();assert_eq!(parts.input,original);assert_eq!(parts.input.as_ptr(),pointer);assert!(parts.output.is_none());
  let mut cancelled=Base64EncodeCursor::new(original.clone(),expected.len()).ok().unwrap();if length>0{cancelled.advance(Base64EncodeGrant {work_units:1,copy_bytes:4,capacity_bytes:expected.len()}).unwrap();}cancelled.cancel();assert!(cancelled.take_output().is_none());assert!(cancelled.advance(Base64EncodeGrant {work_units:1,copy_bytes:4,capacity_bytes:expected.len()}).is_err());assert_eq!(cancelled.withdraw().input,original);
 }}
}

#[test]
fn refused_word_resumes_without_exposing_partial_output(){
 let source=b"foo".to_vec();let mut cursor=Base64EncodeCursor::new(source,4).ok().unwrap();assert_eq!(cursor.next_capacity_byte_demand(),4);
 let receipt=cursor.advance(Base64EncodeGrant {work_units:2,copy_bytes:0,capacity_bytes:4}).unwrap();assert_eq!((receipt.work_units,receipt.read_bytes,receipt.copied_bytes),(2,2,0));assert!(receipt.allocated_capacity_bytes>=4);
 assert_eq!(cursor.advance(Base64EncodeGrant {work_units:1,copy_bytes:0,capacity_bytes:0}).unwrap().work_units,0);assert!(cursor.take_output().is_none());
 assert_eq!(cursor.advance(Base64EncodeGrant {work_units:1,copy_bytes:4,capacity_bytes:0}).unwrap().copied_bytes,4);assert_eq!(cursor.take_output().unwrap(),b"Zm9v");assert_eq!(cursor.withdraw().input,b"foo");
 assert!(Base64EncodeCursor::new(b"foo".to_vec(),3).is_err());
}
