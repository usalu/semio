//! 🧪️ The in-use verdict against the vectors recorded in the schema and the TypeScript module.

use semio_framework_io_ordered_json::Json;
use semio_repo_cache_gc_in_use::*;

#[test]
fn every_recorded_vector_holds() {
    let schema = Json::parse(include_str!("../🧬️schema/🔣️.json")).expect("schema");
    let vectors = schema.get("vectors").expect("vectors").as_array();
    assert!(vectors.len() >= 9);
    for vector in vectors {
        let claims: Vec<Claim> = vector.get("claims").unwrap().as_array().iter().map(|claim| Claim { kind: claim.get("kind").and_then(Json::as_str).unwrap().to_owned(), target: claim.get("target").and_then(Json::as_str).unwrap().to_owned() }).collect();
        let expected = vector.get("verdict").unwrap().as_array();
        let got = verdict(vector.get("path").and_then(Json::as_str).unwrap(), &claims);
        assert_eq!((got.action, got.reason.as_str()), (expected[0].as_str().unwrap(), expected[1].as_str().unwrap()), "{}", vector.get("name").and_then(Json::as_str).unwrap());
    }
}
