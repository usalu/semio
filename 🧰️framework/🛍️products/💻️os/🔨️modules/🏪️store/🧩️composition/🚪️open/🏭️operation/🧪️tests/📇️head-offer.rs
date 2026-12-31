use super::*;

#[test]
fn denied_head_offer_retains_source_until_funded() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📇️head-offer.json")).unwrap();
    let bytes = fixture["copyBytes"].as_u64().unwrap() as usize;
    let fuel = fixture["fuel"].as_u64().unwrap();
    let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
    let grant = RetainedCloneGrant { maximum_items: fixture["deniedItems"].as_u64().unwrap() as usize, maximum_copy_bytes: bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let mut source = Some(vec![9, 7, 5]);
    let pointer = source.as_ref().unwrap().as_ptr();
    let mut reads = 0;
    if head_offer_admitted(grant, demand, fuel) { reads += 1; source.take(); }
    assert_eq!(reads, fixture["expectedReads"][0].as_u64().unwrap());
    assert_eq!(source.as_ref().unwrap().as_ptr(), pointer);
    let grant = RetainedCloneGrant { maximum_items: fixture["fundedItems"].as_u64().unwrap() as usize, ..grant };
    if head_offer_admitted(grant, demand, fuel) { reads += 1; source.take(); }
    assert_eq!(reads, fixture["expectedReads"][1].as_u64().unwrap());
    assert!(source.is_none());
}
