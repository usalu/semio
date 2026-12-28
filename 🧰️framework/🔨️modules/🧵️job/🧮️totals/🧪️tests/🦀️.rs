use super::RetainedCloneTotal;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};

/// ⚖️ Lifetime totals pass the 32-bit maximum while one turn above its grant is still refused.
#[test]
fn lifetime_totals_outlive_32_bits(){
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🧮️totals.json")).unwrap();
    let number=|value:&serde_json::Value|value.as_u64().unwrap();
    for case in law["cases"].as_array().unwrap(){
        let turn=RetainedCloneProgress{copied_bytes:number(&case["copiedBytesPerTurn"]) as usize,..Default::default()};
        let total=(0..number(&case["turns"])).fold(RetainedCloneTotal::default(),|total,_|total.add(turn));
        assert_eq!(total.copied_bytes,number(&case["total"]),"{}",case["name"]);
        assert_eq!(u128::from(total.copied_bytes),u128::from(number(&case["turns"]))*u128::from(number(&case["copiedBytesPerTurn"])));
    }
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:number(&law["turnBytesLimit"]) as usize,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
    assert!(!RetainedCloneProgress{copied_bytes:number(&law["refusedTurnBytes"]) as usize,..Default::default()}.fits(grant));
}
