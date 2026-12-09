//! 🧾️ Rust twin of the waiting-blockers case: the selection equals the independent Python model on every stored world.
//! @see ../../../🧪️tests/🧾️blockers/🟦️.ts
use super::{blockers, evaluate};
use serde_json::Value;

#[test]
fn waiting_request_names_what_it_stands_behind_like_the_independent_oracle() {
    let neutral: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let stored: Value = serde_json::from_str(include_str!("../../../🧪️tests/🔼️upgrade/🧫️fixtures/🔣️.json")).unwrap();
    let vectors: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧾️blockers/🧫️fixtures/🔣️.json")).unwrap();
    let worlds: Vec<&Value> = ["decisions", "agents"].iter().flat_map(|key| stored[*key].as_array().unwrap()).collect();
    for vector in vectors["vectors"].as_array().unwrap() {
        let world = worlds.iter().find(|world| world["name"] == vector["world"]).unwrap();
        let mut policy = neutral["policy"].clone();
        if let Some(quiet) = world["policy"].get("maximumQuiet") { policy["memory"]["maximumQuiet"] = quiet.clone(); }
        let (ledger, queue) = (world["ledger"].as_array().unwrap(), world["queue"].as_array().unwrap());
        let now = world["nowMs"].as_f64().unwrap();
        let evaluation = evaluate(&policy, &world["host"], ledger, queue, now, &|| false).unwrap();
        let named: Vec<(String, String, u64, f64)> = blockers(&policy, ledger, queue, &evaluation, vector["id"].as_str().unwrap(), now, 3).into_iter()
            .map(|row| (row.label, row.state.to_owned(), row.jobs, row.megabytes)).collect();
        let expected: Vec<(String, String, u64, f64)> = vector["expect"].as_array().unwrap().iter()
            .map(|row| (row["label"].as_str().unwrap().to_owned(), row["state"].as_str().unwrap().to_owned(), row["jobs"].as_u64().unwrap(), row["megabytes"].as_f64().unwrap())).collect();
        assert_eq!(named, expected, "{} {}", vector["world"], vector["id"]);
    }
}
