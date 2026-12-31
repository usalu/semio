//! 📚️ Archive history decoding limits.

use super::*;

#[test]
fn archive_history_extent_matches_the_portable_transport_bound(){
   let fixture:serde_json::Value=serde_json::from_str(include_str!("../../admission.json")).unwrap();
   let law=&fixture["history"];
   let limit=law["archiveLimit"].as_u64().unwrap() as u32;
   let limits=DOCUMENT_ARCHIVE_HISTORY_LIMITS;
   assert_eq!(limits.file_bytes,limit);
   assert_eq!(limits.frame_body_bytes,limit);
   assert_eq!(limits.maximum_binary_bytes,limit);
   assert_eq!(DOCUMENT_ARCHIVE_HISTORY_ALLOCATION_BYTES,law["historyAllocationLimit"].as_u64().unwrap() as usize);
   assert_eq!(semio_framework_trace::GUEST_HOST_ANSWER_CEILING_BYTES,law["transportLimit"].as_u64().unwrap() as usize);
   for row in law["cases"].as_array().unwrap(){
       let bytes=|key:&str|row[key].as_u64().unwrap() as u32;
       let accepted=bytes("archiveBytes")<=limits.file_bytes
           &&bytes("frameBodyBytes")<=limits.frame_body_bytes
           &&bytes("binaryBytes")<=limits.maximum_binary_bytes;
       assert_eq!(accepted,row["accepted"].as_bool().unwrap(),"{}",row["name"]);
   }
}

#[test]
fn archive_history_record_bound_is_derived_from_the_byte_ceiling(){
   let law:serde_json::Value=serde_json::from_str(include_str!("../../🧫️fixtures/📚️history-records/🔣️.json")).unwrap();
   let number=|key:&str|law[key].as_u64().unwrap() as u32;
   assert_eq!(DOCUMENT_ARCHIVE_HISTORY_LIMITS.file_bytes,number("archiveMaximumBytes"));
   assert_eq!(HISTORY_MINIMUM_FRAME_BYTES,number("minimumFrameBytes"));
   assert_eq!(DOCUMENT_ARCHIVE_HISTORY_LIMITS.records,number("maximumRecords"));
   for row in law["cases"].as_array().unwrap(){
       assert_eq!(row["records"].as_u64().unwrap()<=u64::from(DOCUMENT_ARCHIVE_HISTORY_LIMITS.records),row["accepted"].as_bool().unwrap(),"{}",row["name"]);
   }
}


