//! 🧵️ A single long path remains pending and unpublished across import turns.
use super::*;

#[test]
fn one_long_path_advances_and_cancels() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🛤️path/🧪️tests/🧫️fixtures/🧵️cursor.json")).unwrap();let initial=fixture["initial"].as_array().unwrap();let delta=fixture["relative"].as_array().unwrap();let end=fixture["end"].as_array().unwrap();let count=fixture["repetitions"].as_u64().unwrap() as usize;
 let path=format!("M{} {}{} L{} {}",initial[0],initial[1],format!(" l{} {}",delta[0],delta[1]).repeat(count),end[0],end[1]);let source=format!("<svg><path d=\"{path}\"/></svg>");
 let mut job=SvgImportJob::new(&source,"long").unwrap();let mut turns=0;while !job.step(1).unwrap().done {turns+=1;}assert!(turns>count);let document=job.take().unwrap();let DrawingLayerNode::Group(group)=&document.layers[0] else{panic!("expected root group")};let DrawingLayerNode::Path(path)=&group.children[0] else{panic!("expected path")};assert_eq!(path.segments.len(),count+2);
 for n in 1..=count{assert_eq!(path.segments[n],PathSegment::Line{to:[initial[0].as_f64().unwrap()+n as f64*delta[0].as_f64().unwrap(),initial[1].as_f64().unwrap()+n as f64*delta[1].as_f64().unwrap()]});}
 assert_eq!(path.segments[count+1],PathSegment::Line{to:[end[0].as_f64().unwrap(),end[1].as_f64().unwrap()]});let mut cancelled=SvgImportJob::new(&source,"cancelled").unwrap();for _ in 0..80{assert!(!cancelled.step(1).unwrap().done);}assert!(cancelled.take().is_err());cancelled.cancel();assert!(cancelled.take().is_err());assert!(cancelled.step(1).is_err());
}
