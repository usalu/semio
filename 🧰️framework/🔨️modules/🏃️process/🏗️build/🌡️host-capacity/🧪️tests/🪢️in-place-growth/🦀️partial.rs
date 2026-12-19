use serde_json::{json,Value};

#[test]
fn in_place_graph_growth_matches_shared_fixture() {
    let fixture:Value=serde_json::from_str(include_str!("🧫️fixtures/partial.json")).unwrap();
    let base:Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let held=fixture["held"].as_u64().unwrap();
        let spare=case["spare"].as_u64().unwrap();
        let reserved=fixture["reserved"].as_u64().unwrap();
        let minimum=fixture["minimum"].as_u64().unwrap();
        let wanted=fixture["wanted"].as_u64().unwrap();
        let host=json!({"version":1,"atMs":1000000,"platform":"darwin","cores":10,"totalMegabytes":16384,"availableMegabytes":fixture["floor"].as_u64().unwrap()+spare,"pressure":case["pressure"],"swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":1,"openFiles":0,"openFilesMaximum":100000,"attachedImages":null});
        let ledger=vec![json!({"id":"plan00001","operation":"graph-plan","jobs":1,"cpu":1,"reservedMegabytes":reserved,"observedMegabytes":held,"admittedAtMs":1,"pid":3,"bootAtMs":1,"retainReservation":true}),json!({"id":"other0001","operation":"run","jobs":1,"cpu":1,"reservedMegabytes":fixture["other"],"observedMegabytes":fixture["other"],"admittedAtMs":1,"pid":4,"bootAtMs":1,"retainReservation":true})];
        let waiters=vec![json!({"request":{"id":"plan00001","operation":"graph-plan","priority":"interactive","minimumJobs":1,"preferredJobs":1,"fixedMegabytes":wanted,"minimumMegabytes":minimum,"perJobMegabytes":0,"cpuPerJob":1},"arrivedAtMs":999000,"pid":3,"upgrade":true})];
        let got=super::evaluate(&base["policy"],&host,&ledger,&waiters,1000000.,&||false).unwrap();
        let decision=&got["decisions"][0];
        let capacity=wanted.min(held+spare);
        let eligible=case["pressure"]!="critical"&&capacity>=minimum&&capacity>reserved;
        assert_eq!(decision["verdict"],if eligible{"admit"}else{"wait"},"{}",case["name"]);
        assert_eq!(decision["reservedMegabytes"].as_u64().unwrap(),if eligible{capacity}else{0},"{}",case["name"]);
    }
}
