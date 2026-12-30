use super::{details, digest, facts, find, key, plan, sync, Look, Said};
use crate::section::{format, section};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

const DAY: [&str; 6] = [".🧬semio", "🦑️repo", "🎫️tickets", "🎆️26", "🌙️12", "☀️22"];

fn list(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }
fn word(value: &Value) -> String { value.as_str().unwrap().to_owned() }

#[test]
fn tickets_and_section_answer_like_typescript() {
    let cases: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let answers: Value = serde_json::from_str(include_str!("📌️answers.json")).unwrap();
    let root = std::env::temp_dir().join(format!("semio-tickets-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let day = DAY.iter().fold(root.clone(), |path, part| path.join(part));
    let put = |slug: &str, status: &str| {
        fs::create_dir_all(day.join(slug)).unwrap();
        fs::write(day.join(slug).join("🎫️ticket.json"), json!({ "status": status }).to_string()).unwrap();
    };
    for ticket in list(&cases["tickets"]) { put(&word(&ticket["slug"]), &word(&ticket["status"])); }
    for (row, expected) in list(&cases["keys"]).iter().zip(list(&answers["keys"])) {
        let found = key(&word(&row[0]), &word(&row[1]), "Cargo.toml");
        assert_eq!((found.title, found.slug), (word(&expected["title"]), word(&expected["slug"])));
    }
    let output = list(&cases["cargo"]).iter().map(Value::to_string).collect::<Vec<_>>().join("\n") + "\nplain line\n{broken";
    let strip = word(&cases["root"]);
    let found = details(&output, &[&strip]);
    let rows: Vec<Value> = found.iter().map(|(name, rows)| json!([name, rows.iter().map(|row| json!({ "error": row.error, "rendered": row.rendered })).collect::<Vec<_>>()])).collect();
    assert_eq!(json!(rows), answers["details"]);
    assert_eq!(digest(&found["a"]), word(&answers["digest"]));
    let errors: BTreeMap<String, Value> = found.iter().map(|(name, rows)| (name.clone(), rows[0].error.clone())).collect();
    let crates: Vec<String> = list(&cases["job"]["crates"]).iter().map(word).collect();
    let built: BTreeSet<String> = list(&cases["built"]).iter().map(word).collect();
    let facts = facts(&crates, "tests", "Cargo.toml", &errors, &built, &found, &|name| if name == "a" { cases["blame"].clone() } else { Value::Null });
    let actions = plan(&facts, &|slug| find(&root, slug));
    assert_eq!(json!(actions.iter().map(|action| json!([action.kind, action.fact.key.slug])).collect::<Vec<_>>()), answers["actions"]);
    let calls = RefCell::new(Vec::new());
    let run = |argv: &[String]| -> Said {
        calls.borrow_mut().push(argv.to_vec());
        if argv[1] == "open" { put("REPAIR-A-TEST-BUILD", "open"); }
        Some(if argv[1] == "reopen" { (2, String::new(), "one\ntwo\nthree\n".into()) } else { (0, String::new(), String::new()) })
    };
    let look = &cases["look"];
    let (revision, origin, command) = (word(&look["revision"]), word(&look["origin"]), word(&look["command"]));
    let look = Look { root: &root, revision: &revision, origin: &origin, command: &command, now: look["now"].as_u64().unwrap() };
    let results = sync(&look, &actions, &run).unwrap();
    assert_eq!(json!(results.iter().map(|row| json!([row.kind, row.slug, row.id, row.failed])).collect::<Vec<_>>()), answers["results"]);
    assert_eq!(json!(*calls.borrow()), answers["calls"]);
    assert_eq!(fs::read_to_string(day.join("REPAIR-A-TEST-BUILD").join("first-errors.md")).unwrap(), word(&answers["report"]));
    for (slug, expected) in ["REPAIR-A-TEST-BUILD", "REPAIR-FINE-TEST-BUILD"].iter().zip(list(&answers["markers"])) {
        let marker: Value = serde_json::from_str(&fs::read_to_string(day.join(slug).join("compile-health.json")).unwrap()).unwrap();
        assert_eq!(&marker, expected);
    }
    fs::remove_dir_all(&root).unwrap();
    let merged = section(list(&cases["records"]), cases["now"].as_u64().unwrap()).unwrap();
    assert_eq!(merged, answers["section"]);
    for (language, limit, name) in [("en", usize::MAX, "en"), ("de", usize::MAX, "de"), ("en", 1, "short")] {
        assert_eq!(json!(format(Some(&merged), language, limit)), answers["lines"][name]);
    }
    assert_eq!(json!(format(None, "de", 40)), answers["lines"]["none"]);
}
