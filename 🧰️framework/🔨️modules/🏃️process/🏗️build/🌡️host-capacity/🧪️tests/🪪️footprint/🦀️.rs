//! 🪪️ Exercises the accounting boundary for unsuccessful physical measurements.
use super::{committed_megabytes, unrealized_megabytes};
use serde_json::{json, Value};

#[test]
fn an_unknown_footprint_keeps_its_full_booking() {
    let rows: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let memory = json!({"rampMilliseconds":1000,"rampLookaheadMilliseconds":200,"unobserved":{"afterMilliseconds":500,"keepBasisPoints":0,"keepMegabytes":256}});
    for case in rows.as_array().unwrap() {
        let now=100000.;
        let mut grant=json!({"reservedMegabytes":1024,"operation":case["operation"],"observedMegabytes":case["observed"],
            "retainReservation":case["retained"],"admittedAtMs":if case["aged"]==true {now-10000.} else {now}});
        if case["unknown"]==true {grant["footprintUnknown"]=true.into();}
        let expected=case["expected"].as_f64().unwrap();
        assert_eq!(committed_megabytes(&memory,12000.,&grant,now),expected,"{}",case["id"]);
        assert_eq!(unrealized_megabytes(&memory,12000.,&grant,0.,now),expected,"{}",case["id"]);
    }
}
