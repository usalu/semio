//! 🔬️ Shares retained and independently generated Rust Cargo forecast vectors.
use super::{Forecast,Value,forecast};
use serde_json::json;

fn check(rows:&[Value],base:&Value){
    for row in rows{
        let mut policy=json!({"memory":{"rampMilliseconds":60000},"estimates":base});
        if let Some(overrides)=row["policy"].as_object(){
            policy["estimates"].as_object_mut().unwrap().extend(overrides.clone());
        }
        let lineage=serde_json::from_value::<Vec<String>>(row["lineage"].clone()).unwrap();
        let wanted=&row["expect"];
        let expected=Forecast{
            ratio_basis_points:wanted["ratioBasisPoints"].as_u64().unwrap(),
            ramp_milliseconds:wanted["rampMilliseconds"].as_u64().unwrap(),
            measured:wanted["measured"].as_bool().unwrap_or(false),
            expected_milliseconds:wanted["expectedMilliseconds"].as_u64(),
        };
        assert_eq!(forecast(&policy,&row["store"],&lineage,row["nowMs"].as_u64().unwrap()),Some(expected),"{}",row["name"]);
    }
}

#[test]
fn cargo_forecast_matches_shared_ratio_ramp_and_own_peak_evidence(){
    let retained:Value=serde_json::from_str(include_str!("../../../🧪️tests/📐️estimates/🧫️fixtures/🔣️.json")).unwrap();
    let cargo:Value=serde_json::from_str(include_str!("../../../🧪️tests/📐️estimates/🧫️fixtures/cargo-forecast.json")).unwrap();
    let base=&retained["policy"];
    check(retained["cases"].as_array().unwrap(),base);
    check(retained["outliers"].as_array().unwrap(),base);
    check(cargo.as_array().unwrap(),base);
}
