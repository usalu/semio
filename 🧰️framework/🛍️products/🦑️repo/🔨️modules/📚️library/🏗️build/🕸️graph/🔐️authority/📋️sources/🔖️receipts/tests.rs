use super::*;
use std::fs;

#[test]
fn a_new_preferred_import_invalidates_negative_membership() {
    let own=crate::source::tests::Fixture::new();
    let material=MaterialAuthority {
        root:own.0.clone(),
        workspace:Workspace::new(&own.0).unwrap(),
        ancestry:ancestry(&own.0,&||false).unwrap(),
        observations:BTreeMap::new(),rows:Vec::new(),graph_rows:0,protocol:String::new(),
    };
    fs::write(own.0.join("candidate.mjs"),"export {};").unwrap();
    let mut read=ConformanceScope {
        material:&material,members:BTreeMap::new(),bytes_remaining:RECEIPTS.text_bound,cancelled:&||false,
    };
    assert!(!read.file("candidate.ts").unwrap());
    assert!(read.file("candidate.mjs").unwrap());
    let candidates=read.members;
    let receipts=ReceiptWorkspace::open(&own.0,&||false).unwrap();
    let source=CurrentSourceAuthority{material,candidates,receipts,derived:Vec::new()};
    assert_eq!(source.recheck(&||false),Ok(()));
    fs::write(own.0.join("candidate.ts"),"export {};").unwrap();
    assert_eq!(source.recheck(&||false),Err(Changed));
}
