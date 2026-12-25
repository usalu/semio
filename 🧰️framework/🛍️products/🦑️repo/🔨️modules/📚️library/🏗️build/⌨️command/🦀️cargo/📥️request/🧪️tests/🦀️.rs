use super::{diagnostic, message, profiled, read_request, transaction_check, Refusal, CONTRACT};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::Value;

#[test]
fn the_corpus_follows_its_own_schema() {
    let mut schema: Value = serde_json::from_str(CONTRACT).unwrap();
    schema["$ref"] = "#/definitions/Fixture".into();
    let validator = OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap();
    assert!(validator.is_valid_json(include_str!("🔣️.json")));
}

#[test]
fn every_refusal_speaks_both_languages() {
    for refusal in [Refusal::MissingDelimiter, Refusal::RepeatedFreshLane, Refusal::RepeatedHold, Refusal::UnknownOption("--x"), Refusal::MissingValue("--capture"), Refusal::MissingOptions, Refusal::ConflictingConfiguration, Refusal::IsolatedFreshLane, Refusal::InvalidParallelism, Refusal::UnknownSubcommand, Refusal::ArgumentBounds, Refusal::InvalidOffload, Refusal::InvalidRequest] {
        let (english, german) = (diagnostic(&refusal, "en"), diagnostic(&refusal, "de"));
        assert!(!english.is_empty() && !german.is_empty() && english != german, "{refusal:?}");
        assert!(!english.contains('{') && !german.contains('{'), "{refusal:?}");
    }
}

#[test]
fn shared_cargo_launcher_requests() {
    let corpus: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in corpus["arguments"].as_array().unwrap() {
        let args = row["argv"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect::<Vec<_>>();
        let admission = read_request(&args, row["environment"]["SEMIO_BUILD_MODE"].as_str());
        if row["request"].is_null() {
            assert!(admission.is_err(), "{}", row["name"]);
        } else {
            assert_eq!(admission.unwrap().json(), row["request"], "{}", row["name"]);
        }
    }
}

#[test]
fn preserves_the_literal_cargo_tail_and_transport_bounds() {
    let mut args = vec!["--store=shared", "--configuration=prototype", "--", "run", "--", "--language=de", "mit Leerzeichen", "🔧"];
    let result = read_request(&args, None).unwrap();
    assert_eq!(result.cargo, &args[3..]);
    let unicode = "🔧".repeat(2049);
    args.push(&unicode);
    assert_eq!(read_request(&args, None), Err(Refusal::ArgumentBounds));
    args.pop();
    args.push("");
    assert_eq!(read_request(&args, None), Err(Refusal::InvalidRequest));
}

#[test]
fn the_configuration_selects_the_cargo_profile() {
    let corpus: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let words = |value: &Value| value.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    for row in corpus["profiles"].as_array().unwrap() {
        let got = profiled(row["configuration"].as_str().unwrap(), &words(&row["cargo"]));
        match (&row["arguments"], got) {
            (Value::Null, Err(refusal)) => assert!(!refusal.contains('{') && refusal.contains(" / "), "{}", row["name"]),
            (expected, Ok(got)) if !expected.is_null() => assert_eq!(got, words(expected), "{}", row["name"]),
            (_, got) => panic!("{}: {got:?}", row["name"]),
        }
    }
}

#[test]
fn the_profile_refusal_names_both_sides_in_both_languages() {
    let text = message("profileConflict", &[("configuration", "release".into()), ("profile", "release".into())]);
    assert!(text.contains("--configuration=release") && text.contains("Das Cargo-Profil"));
}

#[test]
fn a_component_build_selects_the_component_profile_the_typescript_driver_selected() {
    use super::component_profile;
    use semio_repo_build_profile::selected_compositions;
    let vectors: Value = serde_json::from_str(include_str!("../../../../🎚️mode/🦀️profile/🧪️tests/🦀️rust/🧫️fixtures/🔣️.json")).unwrap();
    let root = std::env::temp_dir().join(format!("semio-component-profile-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (path, text) in [("🌎️hub/Cargo.toml", "[workspace]\n"), ("🌎️hub/dag/Cargo.toml", "[package]\nname = \"semio-hub-dag-component\"\nworkspace = \"..\"\n"),
        ("📋️build-owners.json", "{\"owners\":[{\"name\":\"semio-hub-dag-component\",\"manifest\":\"🌎️hub/dag/Cargo.toml\"}]}")] {
        std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        std::fs::write(root.join(path), text).unwrap();
    }
    let words = |rows: &[&str]| rows.iter().map(|row| (*row).to_owned()).collect::<Vec<_>>();
    let mut checked = 0;
    for (configuration, profile, from) in [("prototype", "dev", "profile.prototype."), ("release", "release", "profile.release.")] {
        let row = vectors["renders"].as_array().unwrap().iter().find(|row| row["owner"] == "🌎️hub/Cargo.toml" && row["kind"] == "repository" && row["request"]["mode"] == configuration && row["request"]["target"] == "wasm32-wasip2" && row["request"]["producer"] == "artifact" && row["request"]["compositions"] == serde_json::json!(["semio-hub-dag-component"])).unwrap();
        let expected: Vec<String> = row["result"]["ok"]["selectors"].as_array().unwrap().iter().map(|selector| selector.as_str().unwrap()).filter(|selector| !selector.contains(".inherits=")).map(|selector| selector.replacen(from, &format!("profile.{profile}."), 1)).collect();
        let input = words(&["build", "-p", "semio-hub-dag-component", "--target", "wasm32-wasip2", "--", "--x"]);
        assert_eq!(selected_compositions(&input), Some(vec!["semio-hub-dag-component".to_owned()]));
        let got = component_profile(&root, configuration, &input).unwrap();
        let configs: Vec<String> = got.iter().filter_map(|word| word.strip_prefix("--config=").map(str::to_owned)).collect();
        assert_eq!(configs, expected, "{configuration}");
        assert_eq!(got[got.len() - 2..], ["--".to_owned(), "--x".to_owned()]);
        checked += 1;
    }
    assert_eq!(checked, 2);
    for untouched in [&["build", "-p", "semio-hub-dag-component"][..], &["build", "--target", "wasm32-wasip2", "--workspace"], &["build", "-p", "unknown", "--target", "wasm32-wasip2"]] {
        assert_eq!(component_profile(&root, "prototype", &words(untouched)).unwrap(), words(untouched));
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn retained_transaction_derives_check_from_the_build() {
    let corpus: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let row = corpus["arguments"].as_array().unwrap().iter().find(|row| row["name"] == "release-transaction-owned-hold").unwrap();
    let build: Vec<_> = row["request"]["cargo"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
    let check = transaction_check(&build).unwrap();
    assert_eq!(check[0], "check");
    assert_eq!(&check[1..check.len() - 1], &build[1..]);
    assert_eq!(check.last().map(String::as_str), Some("--lib"));
}
