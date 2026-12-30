//! 🧪 Checks the native projection against the shared CAS status matrix.

use super::*;

#[test]
fn shared_status_cases() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let expected: Value = serde_json::from_str(include_str!("💬️expected.json")).unwrap();
    let schema = semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(include_str!("../🧬️schema/🔣️.json")).unwrap();
    let now = fixture["nowMs"].as_u64().unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let census = if row["census"] == true { &fixture["census"] } else { &Value::Null };
        let partition: Option<Partition> = serde_json::from_value(row["partition"].clone()).unwrap();
        let language = row["language"].as_str().map(str::to_owned);
        let report = render::output(&Request {json:true,language:language.clone()}, "/cas", partition.as_ref(), census, &row["hint"], &Value::Null, now).unwrap();
        schema.validate_json(&report).unwrap();
        let mut report: Value = serde_json::from_str(&report).unwrap();
        assert_eq!(report["effectiveCapBytes"],row["effectiveCapBytes"],"{}",row["name"]);
        assert_eq!(report["holders"].as_array().unwrap().len() as u64,row["holders"].as_u64().unwrap(),"{}",row["name"]);
        assert_eq!(report.as_object_mut().unwrap().remove("census").unwrap(),*census);
        let oracle = &expected[row["name"].as_str().unwrap()];
        assert_eq!(report,oracle["json"],"{}",row["name"]);
        let text = render::output(&Request {json:false,language}, "/cas", partition.as_ref(), census, &row["hint"], &Value::Null, now).unwrap();
        assert!(text.starts_with(if row["language"] == "de" { "Cache-Speicher /cas" } else { "Cache store /cas" }),"{text}");
        assert_eq!(text,oracle["text"].as_str().unwrap());
    }
}

#[test]
fn accepts_read_only_flags_and_refuses_mutation_only_selection() {
    let parse = |words: &[&str]| super::parse(&words.iter().map(|word| word.to_string()).collect::<Vec<_>>());
    assert!(matches!(parse(&["cas","status","--json","--reset","--dry-run"]),Some(Ok(_))));
    assert!(matches!(parse(&["cas","status","--unreferenced"]),Some(Err(_))));
    assert!(matches!(parse(&["cas","status","--other"]),Some(Err(_))));
    assert!(matches!(parse(&["cas","status","--language=fr"]),Some(Err(_))));
    assert!(parse(&["cas","gc"]).is_none());
    assert!(parse(&["cas","status","--help"]).is_none());
}

#[test]
fn selected_checkout_does_not_inherit_stale_policy() {
    use std::{env,fs,path::PathBuf};
    let parent = env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(env::temp_dir,PathBuf::from);
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    let scratch = Scratch(parent.join(format!("cas-policy-{}-{}",std::process::id(),cache::now_ms())));
    fs::create_dir(&scratch.0).unwrap();
    assert!(!supports_workspace(&scratch.0));
    let library = scratch.0.join(LIBRARY);
    for (name, contents) in POLICY_SOURCES {
        let path = library.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path,contents).unwrap();
    }
    assert!(supports_workspace(&scratch.0));
    let (machine, source) = POLICY_SOURCES.last().unwrap();
    let mut changed: Value = serde_json::from_str(source).unwrap();
    changed["hostFreeFloorBytes"] = 1.into();
    fs::write(library.join(machine), changed.to_string()).unwrap();
    assert!(!supports_workspace(&scratch.0));
}
