use super::*;

#[test]
fn launcher_selection_preserves_global_option_and_operand_verdicts() {
    let rows: Value = serde_json::from_str(include_str!("launcher.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let args: Vec<String> = serde_json::from_value(row["args"].clone()).unwrap();
        let actual = rejects_launcher_arguments(&args, |words| (!words.is_empty()).then_some(0));
        assert_eq!(actual, row["rejected"].as_bool(), "{args:?}");
    }
}

#[test]
fn shared_policy_vectors_match_existing_english_and_supply_german() {
    let vectors: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    validator("Platform").validate_json(&vectors["requirements"].to_string()).unwrap();
    let fixture: Platform = serde_json::from_value(vectors["requirements"].clone()).unwrap();
    let verify = |row: &Value, required: &Platform, observed: &Value| {
        let facts = read_facts(&observed.to_string()).unwrap();
        let problems = diagnostics(required, &facts, true);
        assert_eq!(serde_json::to_value(problems.iter().map(|message| &message.en).collect::<Vec<_>>()).unwrap(), row["problems"], "{}",row["id"]);
        assert!(problems.iter().all(|message| !message.de.is_empty() && !message.de.contains('{')));
    };
    for row in vectors["cases"].as_array().unwrap() {
        let mut observed = vectors["facts"].clone();
        observed.as_object_mut().unwrap().extend(row["patch"].as_object().unwrap().clone());
        verify(row, &fixture, &observed);
    }
    for set in ["windows", "neutral"] {
        for row in vectors[set].as_array().unwrap() {
            verify(row, policy().platform(row["platform"].as_str().unwrap()).unwrap(), &row["facts"]);
        }
    }
    let valid = vectors["facts"].to_string();
    assert!(read_facts(&valid.replacen('{', "{\"unowned\":true,", 1)).is_err());
    assert!(read_facts(&valid.replacen('{', "{\"platform\":\"linux\",", 1)).is_err());
    let mut wrong = vectors["facts"].clone();
    wrong["caseSensitive"] = "fold-safe".into();
    assert!(read_facts(&wrong.to_string()).is_err());
    for (group,accepted) in [("accepted",true),("rejected",false)] {
        for row in vectors[group].as_array().unwrap() {
            let args:Vec<String>=serde_json::from_value(row.clone()).unwrap();
            assert_eq!(accepts_arguments(&args),accepted,"{args:?}");
        }
    }
}
