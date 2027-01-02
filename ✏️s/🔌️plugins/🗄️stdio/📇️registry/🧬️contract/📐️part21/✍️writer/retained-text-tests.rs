//! 🧪️ Canonical Part 21 text cursor matches the physical fixtures.
use super::*;
#[test]
fn bounded_text_matches_exact_escape_and_original_writer(){
 let rows:serde_json::Value=serde_json::from_str(include_str!("retained-text-cases.json")).unwrap();
 for row in rows.as_array().unwrap(){
  let source=row["input"].as_str().unwrap();let mut cursor=Part21EscapedTextCursor::new(source);let mut output=Vec::new();let mut complete=false;
  for _ in 0..10000 {match cursor.step(source).unwrap(){Part21TextStep::Pending=>{},Part21TextStep::Fragment(part)=>{assert!(part.bytes().len()<=12);output.extend_from_slice(part.bytes())},Part21TextStep::Complete=>{complete=true;break}}}
  assert!(complete);assert_eq!(std::str::from_utf8(&output).unwrap(),row["expected"].as_str().unwrap());assert_eq!(std::str::from_utf8(&output).unwrap(),super::super::escape_part21_string(source));
 }
 let source=String::from("first");let other=String::from("first");let mut cursor=Part21EscapedTextCursor::new(&source);assert!(cursor.step(&other).is_err());
}
