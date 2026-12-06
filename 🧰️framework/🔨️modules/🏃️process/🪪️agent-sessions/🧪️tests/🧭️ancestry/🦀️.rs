use super::*;

#[test]
fn reads_the_neutral_ancestry_on_all_platforms() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let chain = &fixture["linuxChain"];
    assert_eq!(json!(linux(|path| chain["files"][path].as_str().map(str::to_owned), chain["first"].as_u64().unwrap(), 16)), chain["rows"]);
    let pids = |rows: Vec<Value>| json!(rows.iter().map(|row| &row["pid"]).collect::<Vec<_>>());
    let chain = &fixture["psListing"];
    assert_eq!(pids(ps(chain["text"].as_str().unwrap(), chain["first"].as_u64().unwrap(), 16)), chain["pids"]);
    let chain = &fixture["windows"];
    assert_eq!(pids(windows(&chain["listing"], chain["first"].as_u64().unwrap(), 16)), chain["pids"]);
    assert_eq!(pids(windows(&chain["listing"], chain["orphanFirst"].as_u64().unwrap(), 16)), chain["orphanPids"]);
}
