use super::*;

#[test]
fn reports_the_same_charge_as_admission_for_idle_grants() {
    let policy:Value=serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let policy=&policy["hostCapacity"];
    let fixture:Value=serde_json::from_str(include_str!("🔣️report.json")).unwrap();
    let now=fixture["nowMs"].as_u64().unwrap();
    let host=json!({"version":1,"atMs":now,"platform":"darwin","cores":10,"totalMegabytes":16384,"availableMegabytes":16384,"unmanagedMegabytes":2048,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":1,"openFiles":8000,"openFilesMaximum":245760,"attachedImages":null});
    let empty=evaluate(policy,&host,&[],&[],now as f64,&||false).unwrap();
    assert_eq!(empty["binding"],"budget");
    for row in fixture["cases"].as_array().unwrap(){
        let grant=&row["grant"];
        let result=evaluate(policy,&host,&[grant.clone()],&[],now as f64,&||false).unwrap();
        assert_eq!(result["binding"],"budget","{}",row["name"]);
        let committed=empty["headroomMegabytes"].as_i64().unwrap()-result["headroomMegabytes"].as_i64().unwrap();
        assert_eq!(committed,row["expected"].as_i64().unwrap(),"{}",row["name"]);
        assert_eq!(idle_report(policy,grant,now).unwrap()["chargedMegabytes"],row["expected"],"{}",row["name"]);
    }
}
