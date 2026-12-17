//! 🧪️ Segment scans commit only after complete UTF-8 validation.
use super::history::scan_segment;
use std::{collections::HashSet,io::Cursor};

#[test]
fn segment_vectors_preserve_atomic_utf8_and_bad_rows() {
 let cases:serde_json::Value=serde_json::from_str(include_str!("history-scan.json")).unwrap();
 for row in cases.as_array().unwrap(){
  let mut bytes=row["text"].as_str().unwrap().as_bytes().to_vec();if row["invalidTail"]==true{bytes.push(255);}
  let mut actual=scan_segment(Cursor::new(bytes),|line|serde_json::from_str::<serde_json::Value>(line).ok()?.get("value")?.as_str().map(str::to_owned)).unwrap_or_default().into_iter().collect::<Vec<_>>();actual.sort();
  let mut expected=row["expected"].as_array().unwrap().iter().map(|value|value.as_str().unwrap().to_owned()).collect::<Vec<_>>();expected.sort();
  assert_eq!(actual,expected,"{}",row["name"]);
 }
}

#[test]
fn segment_read_failure_discards_prior_values() {
 struct Broken(bool);
 impl std::io::Read for Broken{fn read(&mut self,buffer:&mut [u8])->std::io::Result<usize>{if self.0{return Err(std::io::ErrorKind::Other.into())}self.0=true;let bytes=b"first\n";buffer[..bytes.len()].copy_from_slice(bytes);Ok(bytes.len())}}
 let result:std::io::Result<HashSet<String>>=scan_segment(Broken(false),|line|Some(line.to_owned()));assert!(result.is_err());
}
