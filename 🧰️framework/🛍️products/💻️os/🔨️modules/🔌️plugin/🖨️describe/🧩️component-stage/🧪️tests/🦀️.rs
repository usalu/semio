use super::*;
use semio_plugin_describe_emitter::contract::same_value;

fn vectors() -> Json { Json::parse(include_str!("🧫️fixtures/🔣️.json")).expect("vectors are valid JSON") }
fn rows<'a>(vectors: &'a Json, name: &str) -> &'a [Json] { vectors.get(name).unwrap_or_else(|| panic!("section {name}")).as_array() }
fn word<'a>(row: &'a Json, key: &str) -> &'a str { row.get(key).and_then(Json::as_str).unwrap_or_else(|| panic!("{key} in {}", row.compact())) }
fn field<'a>(row: &'a Json, key: &str) -> &'a Json { row.get(key).unwrap_or_else(|| panic!("{key} in {}", row.compact())) }
fn words(value: &Json) -> Vec<String> { value.as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect() }

fn expect(row: &Json, actual: Result<Json, Text>) {
    let result = field(row, "result");
    match (result.get("ok"), result.get("error"), actual) {
        (Some(want), _, Ok(got)) => assert!(same_value(want, &got), "{}\nwant {}\n got {}", row.compact(), want.compact(), got.compact()),
        (_, Some(Json::Str(want)), Err(text)) => assert_eq!(&text.en, want, "{}", row.compact()),
        (_, _, actual) => panic!("{}\nactual {actual:?}", row.compact()),
    }
}

#[test]
fn the_describe_argument_law_matches_the_typescript_for_every_environment() {
    let vectors = vectors();
    assert!(rows(&vectors, "describeArguments").len() > 140);
    for row in rows(&vectors, "describeArguments") {
        let mode = row.get("mode").and_then(Json::as_str);
        expect(row, describe_arguments(&words(field(row, "args")), mode, word(row, "platform")).map(|parsed| parsed.json()));
    }
}

#[test]
fn every_refusal_is_bilingual_and_names_the_usage() {
    let refusal = describe_arguments(&[], Some("prototype"), "linux").unwrap_err();
    assert!(refusal.en.starts_with("usage: components describe") && refusal.de.starts_with("Aufruf: components describe"));
    assert_eq!(component_profile(Some("debug")).unwrap_err().de, "Das Komponentenprofil muss release oder prototype sein, nicht \"debug\"");
}

#[test]
fn the_component_cargo_invocation_is_the_one_of_the_release_pass() {
    let vectors = vectors();
    let schema = schemas();
    assert_eq!((schema.target.as_str(), schema.feature_unification.as_str()), (field(&vectors, "componentTarget").as_str().unwrap(), field(&vectors, "featureUnification").as_str().unwrap()));
    for row in rows(&vectors, "cargo") {
        let symbols = row.get("symbols").and_then(Json::as_str) == Some("1");
        let actual = component_cargo(word(row, "package"), word(row, "profile"), symbols).map(|cargo| Json::obj().with("command", Json::str(cargo.command)).with("args", Json::arr(cargo.args.iter().map(Json::str))).with("environment", Json::Obj(cargo.environment.iter().map(|(key, value)| (key.clone(), Json::str(value))).collect())));
        expect(row, actual);
    }
}

#[test]
fn the_canonical_diff_names_each_differing_path() {
    let vectors = vectors();
    for row in rows(&vectors, "diff") {
        let limit = row.get("limit").and_then(Json::as_f64).map_or(40, |limit| limit as usize);
        assert_eq!(Json::arr(canonical_descriptor_diff(field(row, "committed"), field(row, "emitted"), limit).iter().map(Json::str)), *field(row, "result"), "{}", row.compact());
    }
}

#[test]
fn the_profile_independence_sample_rotates_deterministically() {
    let vectors = vectors();
    for row in rows(&vectors, "sample") {
        let ids = words(field(row, "ids"));
        let picked: Vec<&String> = profile_independence_sample(&ids, String::as_str, field(row, "count").as_f64().unwrap() as i64, field(row, "seed").as_f64().unwrap() as i64);
        assert_eq!(Json::arr(picked.into_iter().map(Json::str)), *field(row, "result"), "{}", row.compact());
    }
}

struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!("semio-stage-{}-{}", std::process::id(), COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn text(&self) -> String { self.0.to_string_lossy().replace('\\', "/") }
}

impl Drop for Scratch { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

fn read(path: &std::path::Path) -> Json { std::fs::read_to_string(path).map_or(Json::Null, Json::Str) }

#[test]
fn settling_an_emitted_pair_publishes_verifies_or_keeps_it_locally() {
    let vectors = vectors();
    assert!(rows(&vectors, "settle").len() >= 24);
    for row in rows(&vectors, "settle") {
        let repo = Scratch::new();
        let (owner, directory) = (repo.0.join("owner"), repo.0.join("deliverable"));
        std::fs::create_dir_all(&owner).unwrap();
        if let Some(committed) = row.get("committed").filter(|value| **value != Json::Null) {
            std::fs::write(owner.join(PACK_FILENAME), word(committed, "pack")).unwrap();
            std::fs::write(owner.join(JSON_FILENAME), word(committed, "json")).unwrap();
        }
        let emission = field(row, "emission");
        let emitted = Pair { pack: word(emission, "pack").as_bytes(), json: word(emission, "json").as_bytes() };
        let owner_text = format!("{}/owner", repo.text());
        let actual = settle_descriptor(&repo.text(), "alpha", &owner_text, word(row, "profile"), &format!("{}/deliverable", repo.text()), &emitted, DescribeMode::parse(word(row, "mode")).unwrap());
        let result = field(row, "result");
        let mask = |text: &str| text.replace(&repo.text(), "{repo}");
        match (result.get("ok"), result.get("error"), &actual) {
            (Some(ok), _, Ok(settled)) => {
                assert_eq!(ok.as_array().iter().filter_map(Json::as_str).collect::<Vec<_>>(), settled.drift.iter().map(String::as_str).collect::<Vec<_>>(), "{}", row.compact());
                assert_eq!(field(row, "warnings").as_array().iter().filter_map(Json::as_str).collect::<Vec<_>>(), settled.warning.iter().map(|text| mask(&text.en)).collect::<Vec<_>>().iter().map(String::as_str).collect::<Vec<_>>(), "{}", row.compact());
            }
            (_, Some(Json::Str(want)), Err(refusal)) => { assert_eq!(&mask(&refusal.en), want, "{}", row.compact()); assert!(!refusal.de.is_empty()); }
            _ => panic!("{}\n{actual:?}", row.compact()),
        }
        let want_owner = field(row, "owner");
        assert!(same_value(want_owner, &Json::obj().with("pack", read(&owner.join(PACK_FILENAME))).with("json", read(&owner.join(JSON_FILENAME)))), "{}", row.compact());
        assert!(same_value(field(row, "local"), &Json::obj().with("pack", read(&directory.join(PACK_FILENAME))).with("json", read(&directory.join(JSON_FILENAME)))), "{}", row.compact());
        assert!(std::fs::read_dir(&owner).unwrap().all(|entry| !entry.unwrap().file_name().to_string_lossy().contains(".describe")), "{}", row.compact());
        assert_eq!(field(row, "leftovers").as_array().len(), 0);
    }
}
