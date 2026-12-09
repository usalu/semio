use super::*;
use semio_framework_io_ordered_json::Json;

fn never() -> bool { false }

fn edit(value: &mut Json, pointer: &[Json], set: Option<&Json>) {
    let (first, rest) = pointer.split_first().unwrap();
    let slot = match (value, first) {
        (Json::Obj(rows), Json::Str(key)) => {
            if rest.is_empty() {
                match set { Some(new) => { if let Some(row) = rows.iter_mut().find(|row| row.0 == *key) { row.1 = new.clone(); } else { rows.push((key.clone(), new.clone())); } } None => rows.retain(|row| row.0 != *key) }
                return;
            }
            &mut rows.iter_mut().find(|row| row.0 == *key).unwrap().1
        }
        (Json::Arr(items), Json::Int(index)) => {
            if rest.is_empty() { items[*index as usize] = set.unwrap().clone(); return; }
            &mut items[*index as usize]
        }
        _ => panic!("pointer"),
    };
    edit(slot, rest, set);
}

fn apply(document: &mut Json, edits: &Json) {
    for one in edits.as_array() {
        edit(document, one.get("pointer").unwrap().as_array(), one.get("set"));
    }
}

fn build(fixture: &Json, mutation: &Json, directory: &Path) {
    let base = directory.join(ROOT);
    std::fs::create_dir_all(base.join("📇️registry")).unwrap();
    let names: Vec<&str> = fixture.get("names").unwrap().as_array().iter().filter_map(Json::as_str).collect();
    let paths = Json::arr(names.iter().map(|name| Json::str(format!("../🗿️artifacts/{name}/{DEFINITION}"))));
    std::fs::write(base.join(CATALOG), Json::obj().with("artifact_definition_paths", paths).pretty()).unwrap();
    let template = fixture.get("template").unwrap().compact();
    let targets = |name: &str| -> Vec<Json> {
        let mut all = vec![(mutation.get("artifact").unwrap().as_str().unwrap().to_owned(), mutation.get("edits").unwrap().clone())];
        all.extend(mutation.get("more").unwrap().as_array().iter().map(|more| (more.get("artifact").unwrap().as_str().unwrap().to_owned(), more.get("edits").unwrap().clone())));
        all.into_iter().filter(|row| row.0 == name).map(|row| row.1).collect()
    };
    for name in &names {
        let mut document = Json::parse(&template.replace("ARTIFACT", name)).unwrap();
        if let Some(edits) = fixture.get("baseEdits").and_then(|base| base.get(name)) { apply(&mut document, edits); }
        for edits in targets(name) { apply(&mut document, &edits); }
        let folder = base.join(ARTIFACTS).join(name);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(DEFINITION), document.pretty()).unwrap();
        std::fs::write(folder.join("🟦️.ts"), "import \"./📜️artifact-definition.json\";\nexport { definition }\n").unwrap();
    }
    std::fs::create_dir_all(base.join("📇️registry")).unwrap();
    std::fs::write(base.join("📇️registry/🦀️.rs"), "pub fn format_descriptors() {}\npub fn artifact_definitions() {}\n").unwrap();
}

fn outcome(result: Result<Json, String>, expected: &Json) -> (String, String) {
    match (result, expected.get("error")) {
        (Err(actual), Some(error)) => (actual, error.as_str().unwrap().to_owned()),
        (Ok(value), None) => (if expected.get("ok").and_then(Json::as_str).is_some() { value.pretty() } else { "true".to_owned() }, expected.get("ok").and_then(Json::as_str).map_or("true".to_owned(), str::to_owned)),
        (Ok(_), Some(error)) => ("no error".to_owned(), error.as_str().unwrap().to_owned()),
        (Err(actual), None) => (actual, "no error".to_owned()),
    }
}

#[test]
fn ledger_and_gates_match_the_typescript_oracle() {
    let fixture = Json::parse(include_str!("../../🎛️commands/🗄️stdio/🧫️fixtures/🔣️.json")).unwrap();
    for mutation in fixture.get("mutations").unwrap().as_array() {
        let id = mutation.get("id").unwrap().as_str().unwrap();
        let directory = std::env::temp_dir().join(format!("semio-stdio-ledger-{id}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        build(&fixture, mutation, &directory);
        let ledger = artifact_ledger(&directory, &never);
        let (actual, expected) = outcome(ledger, mutation.get("ledger").unwrap());
        assert_eq!(actual, expected, "ledger {id}");
        let (actual, expected) = outcome(run_structural_gate(&directory, "quick", &never), mutation.get("quick").unwrap());
        assert_eq!(actual, expected, "quick {id}");
        let (actual, expected) = outcome(run_structural_gate(&directory, "codec", &never), mutation.get("codec").unwrap());
        assert_eq!(actual, expected, "codec {id}");
        let _ = std::fs::remove_dir_all(&directory);
    }
}

#[test]
fn cancellation_stops_the_catalog_read() {
    let fixture = Json::parse(include_str!("../../🎛️commands/🗄️stdio/🧫️fixtures/🔣️.json")).unwrap();
    let directory = std::env::temp_dir().join(format!("semio-stdio-ledger-cancel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    build(&fixture, &fixture.get("mutations").unwrap().as_array()[0], &directory);
    assert_eq!(artifact_ledger(&directory, &|| true), Err("cancelled".to_owned()));
    let _ = std::fs::remove_dir_all(&directory);
}
