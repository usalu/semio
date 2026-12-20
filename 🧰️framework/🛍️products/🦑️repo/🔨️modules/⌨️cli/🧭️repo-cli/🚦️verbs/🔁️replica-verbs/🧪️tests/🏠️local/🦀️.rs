//! 🧪️ Runs neutral local receipt vectors and exercises the direct native status route.

use super::*;

#[test]
fn local_receipts_are_bound_to_the_verified_process() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut input = fixture["base"].clone();
        input.as_object_mut().unwrap().extend(row["patch"].as_object().unwrap().clone());
        let now = input["now"].as_u64().unwrap();
        let birth = |_: u64| Some(Birth {
            parent: input["birth"]["parent"].as_u64()?,
            start_ms: input["birth"]["startMs"].as_u64()?,
        });
        let (daemon, supervisor) = daemon(&input["lock"], &input["beat"], now, &birth)
            .map_or((Value::Null, false), |(daemon, birth)| (daemon, supervisor(&input["boot"], &input["beat"], birth, now).is_some()));
        let marker = (input["marker"].clone(), input["markerModified"].as_u64().unwrap());
        let ready = readiness(Some(&marker), &daemon, now).unwrap_or("unavailable");
        let outcome = json!({"daemon": !daemon.is_null(), "supervisor": supervisor, "ready": ready, "staged": staged(&input["gate"], now).is_some()});
        assert_eq!(outcome, row["expected"], "{}", row["name"]);
    }
}

#[test]
fn local_status_never_enters_the_exhaustive_gather() {
    let root = std::env::temp_dir().join(format!("replica-local-{}", std::process::id()));
    let directory = root.join(".cache/f");
    fs::create_dir_all(&directory).unwrap();
    let checkpoint = fs::File::create(directory.join("state.ckp")).unwrap();
    checkpoint.set_len(267_010_218).unwrap();
    let oversized = fs::File::create(directory.join("daemon.lock")).unwrap();
    oversized.set_len(16_385).unwrap();
    assert!(receipt(&directory.join("daemon.lock")).is_none());
    let mut output = Vec::new();
    let mut write = |text: &str| output.push(text.to_owned());
    let mut context = Context { root: root.clone(), environment: &|_| None, cancelled: &|| false, write: &mut write, notice: &mut |_| {} };
    let args = ["--json".to_owned(), "--local".to_owned()];
    assert_eq!(super::super::run_with(&mut context, &args, |_, _, _, _| panic!("exhaustive status entered")).unwrap(), 0);
    let mut schema: Value = serde_json::from_str(super::super::super::SCHEMA).unwrap();
    schema["$ref"] = json!("#/definitions/LocalStatus");
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap().validate_json(&output[0]).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&output[0]).unwrap()["ready"], "unavailable");
    fs::remove_dir_all(&root).unwrap();
}
