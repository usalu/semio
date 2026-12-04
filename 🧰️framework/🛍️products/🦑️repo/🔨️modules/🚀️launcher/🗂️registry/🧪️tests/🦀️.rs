use super::*;

#[test]
fn live_registry_revisions_match_shared_contract_cases() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut validator = None;
    for row in rows {
        let name = row["name"].as_str().unwrap();
        let mut registry: Value = serde_json::from_str(RAW).unwrap();
        let operation = row["op"].as_str().unwrap();
        if matches!(operation, "set" | "remove") {
            let (last, parents) = row["path"].as_array().unwrap().split_last().unwrap();
            let target = parents.iter().fold(&mut registry, |value, segment| match segment.as_str() {
                Some(key) => &mut value[key],
                None => &mut value[segment.as_u64().unwrap() as usize],
            });
            if operation == "remove" {
                assert!(target.as_object_mut().unwrap().remove(last.as_str().unwrap()).is_some());
            } else if let Some(key) = last.as_str() {
                target[key] = row["value"].clone();
            } else {
                target[last.as_u64().unwrap() as usize] = row["value"].clone();
            }
        }
        let mut encoded = registry.to_string();
        let oracle = validator.get_or_insert_with(|| OwnedJsonSchemaValidator::compile(SCHEMA).unwrap());
        assert_eq!(oracle.is_valid_json(&encoded), row["schema"], "{name}");
        if operation == "duplicate" { encoded = format!("{{\"contract\":1,{}", &encoded[1..]); }
        let result = inspect(encoded.as_bytes());
        let category = match result {
            Ok((value, true)) => { assert_eq!(value, registry); "native" }
            Ok((_, false)) => "handoff",
            Err(Problem::Malformed(_)) => "malformed",
            Err(Problem::Contract(_)) => "contract",
            Err(Problem::Incomplete) => "incomplete",
            Err(Problem::Selected(_)) => "selected",
            Err(Problem::Runtime(_)) => "runtime",
            Err(Problem::Distribution(_)) => "distribution",
            Err(Problem::Entry(_)) => "entry",
            Err(Problem::Message(_)) => "message",
            Err(error) => panic!("unexpected failure in {name}: {error:?}"),
        };
        assert_eq!(category, row["native"], "{name}");
    }
}
