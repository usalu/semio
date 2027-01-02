//! 🧪️ Full physical parser cancellation preserves the actual source and comments.
use super::*;
#[test]
fn full_document_controlled_preserves_grammar_and_cancels_at_real_frontiers(){
 let fixture=semio_framework_pack_json::parse(include_str!("controlled-full.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
 let text=fixture["source"].as_str().unwrap();
 let expected=parse_part21(text).unwrap();
 let mut comments=Vec::new();
 let actual=parse_part21_with_comments_controlled(text,&mut |start,end|comments.push((start,end)),&mut |_|true).unwrap();
 assert_eq!(actual,expected);assert_eq!(comments.len(),1);
 for row in fixture["checkpoints"].as_array().unwrap(){
  let limit=row.as_u64().unwrap() as usize;
  let result=parse_part21_controlled(text,&mut |offset|offset<limit);
  assert!(matches!(result,Err(ControlledPart21Error::Cancelled{offset}) if offset>=limit));
 }
}
