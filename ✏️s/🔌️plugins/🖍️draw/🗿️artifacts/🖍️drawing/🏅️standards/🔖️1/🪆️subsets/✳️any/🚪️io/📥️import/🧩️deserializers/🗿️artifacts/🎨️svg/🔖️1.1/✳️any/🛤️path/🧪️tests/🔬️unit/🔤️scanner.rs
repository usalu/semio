//! 🔤️ Text cursor budgets whitespace and long numeric tokens and matches the first-party parser.
use super::*;

#[test]
fn path_scanner_budgets_whitespace_and_a_single_long_numeric_token() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔤️scanner.json")).unwrap();let padding=fixture["padding"].as_u64().unwrap() as usize;let digits=fixture["digits"].as_u64().unwrap() as usize;let end:Vec<f64>=fixture["end"].as_array().unwrap().iter().map(|value|value.as_f64().unwrap()).collect();
 let source=format!("M{}{} 0 L{} {}"," ".repeat(padding),"0".repeat(digits),end[0],end[1]);let mut job=EditableSvgTextPathCursor::new(&source);
 for _ in 0..100 {assert!(!job.advance(8).unwrap());}assert!(job.finish().is_err());let mut turns=100;while !job.advance(8).unwrap() {turns+=1;}assert!(turns>(padding+digits)/8);
 let result=job.finish().unwrap();assert_eq!(result,vec![PathSegment::Move{to:[0.0,0.0]},PathSegment::Line{to:[end[0],end[1]]}]);assert_eq!(result,parse_editable_svg_path(&source).unwrap());
 let mut cancelled=EditableSvgTextPathCursor::new(&source);assert!(!cancelled.advance(padding+5).unwrap());cancelled.cancel();assert!(cancelled.finish().is_err());assert!(cancelled.advance(1).is_err());
}

#[test]
fn numeric_and_compact_arc_grammar_stays_exact_across_small_budgets() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔤️scanner.json")).unwrap();
 for source in fixture["valid"].as_array().unwrap().iter().map(|row|row.as_str().unwrap()) {
  let expected=parse_editable_svg_path(source).unwrap();assert_eq!(parse_editable_svg_text_path(source).unwrap(),expected,"{source}");
  for budget in [1,3,11] {let mut job=EditableSvgTextPathCursor::new(source);while !job.advance(budget).unwrap() {}assert_eq!(job.finish().unwrap(),expected,"{source}");}
 }
 for row in fixture["invalid"].as_array().unwrap() {
  let source=row["source"].as_str().unwrap();let mut job=EditableSvgTextPathCursor::new(source);let error=loop {match job.advance(1) {Ok(true)=>panic!("{source} must fail"),Ok(false)=>{},Err(error)=>break error}};
  assert!(error.contains(row["error"].as_str().unwrap()),"{source}: {error}");assert!(job.finish().is_err());
 }
}
