use super::*;

#[test]
fn shared_light_lane_cases() {
    let rows:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let (decisions,host,remaining)=light_lane(&row["policy"],&row["host"],row["ledger"].as_array().unwrap(),row["waiters"].as_array().unwrap()).unwrap();
        let expected=row["expected"]["decisions"].as_array().unwrap();
        assert_eq!(decisions.len(),expected.len(),"{}",row["name"]);
        for (actual,expected) in decisions.iter().zip(expected) {
            for key in ["id","verdict","reason"] { assert_eq!(actual[key],expected[key],"{}",row["name"]); }
            for key in ["jobs","reservedMegabytes"] { assert_eq!(actual.number(key),expected.number(key),"{}",row["name"]); }
        }
        assert_eq!(host.number("availableMegabytes"),row["expected"].number("availableMegabytes"),"{}",row["name"]);
        let ids:Vec<_>=remaining.iter().map(|value|value["request"].text("id")).collect();
        assert_eq!(json!(ids),row["expected"]["remaining"],"{}",row["name"]);
    }
    assert!(light_lane(&json!({}),&json!({}),&[],&[]).is_none());
}
