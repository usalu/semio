//! 💳️ Tests bounded charges from the selected evaluator pass.
use super::{evaluate,evaluate_with_charges};
use serde_json::{json,Value};

#[test]
fn charge_detail_reconciles_the_report_without_changing_decisions() {
    let f:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let now=f["decisionAtMs"].as_f64().unwrap();
    let policy=json!({"memory":{"floorMinimumMegabytes":256,"floorMaximumMegabytes":256,"rampMilliseconds":1000,"budgetBasisPoints":10000}});
    let host=json!({"atMs":f["sampleAtMs"],"totalMegabytes":16000,"availableMegabytes":12000,"cores":10,"load":0});
    let row=|id:String,observed:Value|json!({"id":id,"operation":"command","jobs":1,"cpu":1,"admittedAtMs":now,
        "reservedMegabytes":f["reserved"],"retainReservation":true,"observedMegabytes":observed});
    let mut ledger:Vec<_>=(0..f["active"].as_u64().unwrap()).rev().map(|i|
        row(format!("grant-{i:02}"),if i%2==0{f["known"].clone()}else{Value::Null})).collect();
    let mut nested=row("nested".into(),Value::Null);
    nested["nestedIn"]="grant-00".into();
    let mut lent=row("lent".into(),Value::Null);
    lent["lentSinceMs"]=f["sampleAtMs"].clone();
    ledger.extend([nested,lent]);
    let default=evaluate(&policy,&host,&ledger,&[],now,&||false).unwrap();
    let mut detailed=evaluate_with_charges(&policy,&host,&ledger,&[],now,&||false).unwrap();
    let detail=detailed.as_object_mut().unwrap().remove("grantCharges").unwrap();
    assert_eq!(detailed,default);
    for (out,key) in [("activeCount","active"),("decisionAtMs","decisionAtMs"),("committedMegabytes","committed"),("unrealizedMegabytes","unrealized"),("nestedGrants","nested"),("lentGrants","lent")] {
        assert_eq!(detail[out],f[key],"{out}");
    }
    assert_eq!(detail["truncated"],true);
    let rows=detail["rows"].as_array().unwrap();
    assert_eq!(rows.len(),f["limit"].as_u64().unwrap() as usize);
    assert_eq!(rows[0]["id"],"grant-00");
    assert_eq!(rows[0]["creditedMegabytes"],f["known"]);
    assert!(rows[1]["creditedMegabytes"].is_null());
    assert_eq!(rows.last().unwrap()["id"],"grant-31");
    assert!(evaluate_with_charges(&policy,&host,&ledger,&[],now,&||true).is_none());
}
