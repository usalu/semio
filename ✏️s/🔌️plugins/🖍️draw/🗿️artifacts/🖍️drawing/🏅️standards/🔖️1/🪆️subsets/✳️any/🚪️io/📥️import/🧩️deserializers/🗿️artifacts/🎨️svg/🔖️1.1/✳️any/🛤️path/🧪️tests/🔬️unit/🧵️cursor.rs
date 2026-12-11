//! 🧵️ Decoded cursor preserves neutral SVG results and retires cancellation.
use super::*;

#[test]
fn decoded_cursor_matches_neutral_paths() {
 let cases:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
 for row in cases.as_array().unwrap().iter().filter(|row|!row["after"].is_null()) {let commands=parse_path_data(row["source"].as_str().unwrap()).unwrap();let expected=serde_json::from_value::<Vec<PathSegment>>(row["after"].clone()).unwrap();for budget in [1,2,100] {let mut job=EditableSvgPathCursor::new(commands.clone());while !job.advance(budget).unwrap() {}assert_eq!(job.finish().unwrap(),expected,"{}",row["name"]);}if commands.len()>1 {let mut job=EditableSvgPathCursor::new(commands);assert!(!job.advance(1).unwrap());assert!(job.retire(1).is_err());job.cancel();assert!(job.finish().is_err());while !job.retire(1).unwrap() {}}}
}

#[test]
fn long_decoded_relative_run_is_resumable() {
 let row:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🧵️cursor.json")).unwrap();let initial=row["initial"].as_array().unwrap();let delta=row["relative"].as_array().unwrap();let count=row["repetitions"].as_u64().unwrap() as usize;let end=row["end"].as_array().unwrap();
 let source=format!("M{} {}{} L{} {}",initial[0],initial[1],format!(" l{} {}",delta[0],delta[1]).repeat(count),end[0],end[1]);let commands=parse_path_data(&source).unwrap();let mut job=EditableSvgPathCursor::new(commands.clone());let mut turns=0;while !job.advance(7).unwrap(){turns+=1;}assert!(turns>1);let result=job.finish().unwrap();assert_eq!(result.len(),count+2);
 for n in 1..=count {assert_eq!(result[n],PathSegment::Line{to:[initial[0].as_f64().unwrap()+n as f64*delta[0].as_f64().unwrap(),initial[1].as_f64().unwrap()+n as f64*delta[1].as_f64().unwrap()]});}assert_eq!(result.last(),Some(&PathSegment::Line{to:[end[0].as_f64().unwrap(),end[1].as_f64().unwrap()]}));let mut cancelled=EditableSvgPathCursor::new(commands);assert!(!cancelled.advance(97).unwrap());cancelled.cancel();assert!(cancelled.finish().is_err());let mut turns=0;while !cancelled.retire(7).unwrap(){turns+=1;}assert!(turns>1);
}
