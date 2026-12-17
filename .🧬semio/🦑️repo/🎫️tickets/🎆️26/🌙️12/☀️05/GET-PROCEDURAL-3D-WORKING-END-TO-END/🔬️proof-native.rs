#[path = "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️export-input/🦀️.rs"]
mod proof;
fn main() {
 let mut p=proof::ExportEvaluationProof::default();
 p.begin(4,[1;32],(1,0),2,false); p.confirm(4,[1;32],(1,0),2); p.complete(4,[1;32],(7,0),0,true); assert!(!p.failed(4,[1;32]));
 p.complete(4,[1;32],(1,0),0,true); assert!(p.failed(4,[1;32])); assert!(!p.failed(5,[1;32])); assert!(!p.failed(4,[2;32])); assert!(!p.authorizes(4,[1;32]));
 p.begin(4,[1;32],(2,0),3,false); assert!(!p.failed(4,[1;32])); p.confirm(4,[1;32],(2,0),3); p.complete(4,[1;32],(2,0),0,false); assert!(p.authorizes(4,[1;32]));
 p.invalidate(); assert!(!p.authorizes(4,[1;32]));
 let mut q=proof::ExportEvaluationProof::default(); q.begin(4,[1;32],(1,0),2,false); q.confirm(4,[1;32],(1,0),2); q.complete(4,[1;32],(1,0),1,true); assert!(!q.failed(4,[1;32]));
 println!("matching failure, isolation, revocation, and pending verified");
}
