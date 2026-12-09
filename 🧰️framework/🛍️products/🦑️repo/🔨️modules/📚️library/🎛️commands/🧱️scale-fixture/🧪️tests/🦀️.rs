use super::*;
use serde_json::Value;

fn never() -> bool { false }

fn parameter(value: &Value) -> f64 { value.as_str().map_or_else(|| value.as_f64().unwrap_or(f64::NAN), |_| f64::NAN) }

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-scale-fixture-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn rendering_matches_the_typescript_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["vectors"].as_array().unwrap() {
        let rendered = render(parameter(&row["plugins"]), parameter(&row["extensions"]), parameter(&row["seed"]), &never).unwrap();
        assert_eq!(rendered.registry, row["registryJson"].as_str().unwrap(), "{row}");
        assert_eq!(rendered.catalog, row["catalogJson"].as_str().unwrap(), "{row}");
    }
}

#[test]
fn preview_matches_the_typescript_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["preview"].as_array().unwrap() {
        let root = scratch("preview");
        let args: Vec<String> = row["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let context = Context { root: &root, language: "en", cancelled: &never };
        assert_eq!(preview(&context, &args, &mut out, &mut err), 0);
        assert_eq!(String::from_utf8(out).unwrap().trim_end(), row["output"].as_str().unwrap(), "{row}");
        let _ = std::fs::remove_dir_all(root);
    }
}

#[test]
fn base64_matches_the_standard_alphabet() {
    for (bytes, text) in [(&b""[..], ""), (b"f", "Zg=="), (b"fo", "Zm8="), (b"foo", "Zm9v"), (b"foob", "Zm9vYg==")] { assert_eq!(base64(bytes), text); }
}

#[test]
fn flags_match_the_typescript_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["flags"].as_array().unwrap() {
        let segments: Vec<String> = row["segments"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
        let actual = flag(&segments, row["name"].as_str().unwrap(), row["fallback"].as_f64().unwrap());
        match row["value"].as_str() {
            Some(_) => assert!(actual.is_nan(), "{row}"),
            None => assert_eq!(actual, row["value"].as_f64().unwrap(), "{row}"),
        }
    }
}

#[test]
fn the_default_fixture_has_2550_records() {
    let rendered = render(50.0, 50.0, 1.0, &never).unwrap();
    assert_eq!(rendered.records, 2550);
}

#[test]
fn cancellation_stops_rendering() {
    assert!(render(50.0, 50.0, 1.0, &|| true).is_none());
}

#[test]
fn generate_then_check_is_fresh_and_tampering_is_stale() {
    let root = scratch("fresh");
    let args: Vec<String> = ["--plugins", "3", "--extensions=2", "--seed", "9"].map(String::from).to_vec();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let context = Context { root: &root, language: "en", cancelled: &never };
    assert_eq!(generate(&context, &args, &mut out, &mut err), 0);
    assert!(String::from_utf8(out.clone()).unwrap().starts_with("scale-fixture generate: 9 records (plugins=3 extensions=2 seed=9) -> "));
    out.clear();
    assert_eq!(run(&context, &["check".to_owned()], &mut out, &mut err), 0);
    assert_eq!(String::from_utf8(out).unwrap(), "scale-fixture check: fresh\n");
    std::fs::write(generated_directory(&root).join(REGISTRY), "{}\n").unwrap();
    assert_eq!(run(&context, &["check".to_owned()], &mut Vec::new(), &mut err), 1);
    assert!(String::from_utf8(err).unwrap().contains("are stale"));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn unexpected_output_and_unknown_subcommands_are_refused_in_both_languages() {
    let root = scratch("refuse");
    std::fs::create_dir_all(generated_directory(&root).join("stray")).unwrap();
    for (language, expected) in [("en", "Unexpected scale-fixture output requires explicit review"), ("de", "Unerwartete Skalierungs-Fixture-Ausgabe")] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let context = Context { root: &root, language, cancelled: &never };
        assert_eq!(generate(&context, &[], &mut out, &mut err), 1);
        assert!(String::from_utf8(err).unwrap().contains(expected));
    }
    let mut err = Vec::new();
    let context = Context { root: &root, language: "de", cancelled: &never };
    assert_eq!(run(&context, &["bogus".to_owned()], &mut Vec::new(), &mut err), 1);
    assert!(String::from_utf8(err).unwrap().contains("unbekannter scale-fixture-Unterbefehl: bogus"));
    let _ = std::fs::remove_dir_all(root);
}
