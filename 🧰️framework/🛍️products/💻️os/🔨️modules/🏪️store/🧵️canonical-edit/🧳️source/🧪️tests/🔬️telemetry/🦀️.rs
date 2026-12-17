use super::*;

#[test]
fn wide_quote_matches_shared_window_cases() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("📐️widening.json")).unwrap();
    for row in rows.as_array().unwrap(){
        let number=|key:&str|row[key].as_u64().unwrap() as usize;
        let active=row["hash"].as_bool().unwrap()&&row["wide"].as_bool().unwrap();
        let demand=RetirementDemand{copy_bytes:number("base"),capacity_bytes:2,release_bytes:3,depth:4,..Default::default()};
        let grant=RetainedCloneGrant{maximum_copy_bytes:number("credit"),maximum_capacity_bytes:20,maximum_release_bytes:30,..Default::default()};
        let quote=quote_window(demand,grant,number("window"),active);
        assert_eq!(quote.copy_bytes,number("expected"));
        assert_eq!((quote.capacity_bytes,quote.release_bytes,quote.depth),if active{(20,30,4)}else{(2,3,4)});
    }
}

#[test]
fn seal_telemetry_accumulates_and_drains() {
    take_seal_traversal_costs();
    take_seal_windows();
    note_seal_traversal(0, RetainedCloneProgress { copied_items: 2, copied_bytes: 9, ..Default::default() });
    note_seal_traversal(0, RetainedCloneProgress { copied_items: 1, copied_bytes: 4, ..Default::default() });
    note_seal_window(SealWindow::Refused, 7);
    note_seal_window(SealWindow::Refused, 3);
    assert_eq!(take_seal_traversal_costs(), vec![("semantic", SealTraversalCost { advances: 2, copied_items: 3, copied_bytes: 13 })]);
    assert_eq!(take_seal_windows(), [(0, 0), (2, 10), (0, 0)]);
    assert!(take_seal_traversal_costs().is_empty());
    assert_eq!(take_seal_windows(), [(0, 0); 3]);
}
