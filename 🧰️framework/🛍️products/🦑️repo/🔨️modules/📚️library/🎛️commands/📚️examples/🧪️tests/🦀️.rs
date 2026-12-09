use super::*;
use semio_framework_repo_discovery::taxonomy::TAXONOMY_PATH;
use serde_json::Value;
use std::path::PathBuf;

const TAXONOMY: &str = include_str!("../../../🔣️taxonomy.json");
const POLICY: &str = include_str!("../../../⚡️caching/🔣️policy.json");
const POLICY_PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json";

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-examples-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn materialize(root: &Path, files: &Value) {
    for (path, content) in files.as_object().unwrap() {
        let target = root.join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, content.as_str().unwrap()).unwrap();
    }
    for (path, content) in [(TAXONOMY_PATH, TAXONOMY), (POLICY_PATH, POLICY)] {
        std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        std::fs::write(root.join(path), content).unwrap();
    }
}

fn execute(root: &Path, language: &str, args: &[String]) -> (i32, Vec<String>, Vec<String>) {
    let never = || false;
    let context = Context { root, language, cancelled: &never };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&context, args, &mut out, &mut err);
    let lines = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap().lines().map(str::to_owned).collect::<Vec<_>>();
    (code, lines(out), lines(err))
}

fn strings(value: &Value) -> Vec<String> { value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect() }

fn native_wording(line: &str) -> String {
    match line.strip_prefix("THROW ") { Some(message) => format!("[examples] {message}"), None => line.replace("repo ./📜️script.ts examples", "repo examples") }
}

#[test]
fn every_vector_matches_the_typescript_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let root = scratch(case["id"].as_str().unwrap());
        materialize(&root, &case["files"]);
        for run_row in case["runs"].as_array().unwrap() {
            let args = strings(&run_row["args"]);
            let (code, out, err) = execute(&root, "en", &args);
            let label = format!("{} {args:?}", case["id"]);
            assert_eq!(code, run_row["code"].as_i64().unwrap() as i32, "{label}");
            assert_eq!(out, strings(&run_row["out"]), "{label}");
            assert_eq!(err, strings(&run_row["err"]).iter().map(|line| native_wording(line)).collect::<Vec<_>>(), "{label}");
        }
        let _ = std::fs::remove_dir_all(root);
    }
}

#[test]
fn german_wording_keeps_the_machine_readable_parts() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == "everything-wrong").unwrap();
    let root = scratch("german");
    materialize(&root, &case["files"]);
    let (code, _, err) = execute(&root, "de", &["verify".to_owned()]);
    assert_eq!(code, 1);
    assert!(err[0].starts_with("[examples.verify] high taxonomy/semio-examples: "));
    assert!(err[0].contains("darf im Plugin-Wurzelverzeichnis nicht existieren"));
    assert!(err.last().unwrap().ends_with("Verstoß/Verstöße"));
    let (_, out, _) = execute(&root, "de", &["list".to_owned(), "nomatch".to_owned()]);
    assert_eq!(out, ["[examples.list] (keine)"]);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn cancellation_returns_130_with_the_localized_line() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == "complete-unit").unwrap();
    let root = scratch("cancel");
    materialize(&root, &case["files"]);
    let always = || true;
    let context = Context { root: &root, language: "de", cancelled: &always };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run(&context, &["verify".to_owned()], &mut out, &mut err), 130);
    assert_eq!(String::from_utf8(err).unwrap(), "[examples] Abgebrochen.\n");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn slug_pattern_matches_the_schema_regex_vectors() {
    for (slug, expected) in [("🎬️demo-session", true), ("x\u{FE0F}a1-b2", true), ("\u{FE0F}abc", false), ("🎬️Zed", false), ("🎬️a--b", false), ("🎬️a-", false), ("plain", false), ("a\u{FE0F}b\u{FE0F}c", true), ("a\nb\u{FE0F}c", false)] {
        assert_eq!(taxonomy_shape_examples::slug_ok(slug), expected, "{slug:?}");
    }
}

fn crates_of(rows: &Value, lib: &str) -> Vec<CrateRef> {
    rows.as_array().unwrap().iter().map(|row| CrateRef { dir: row["ownerRel"].as_str().unwrap().to_owned(), lib_rel_path: lib.to_owned(), target_rel_paths: Vec::new(), role: "plugin".to_owned(), owner_rel: row["ownerRel"].as_str().unwrap().to_owned(), plugin_id: row["pluginId"].as_str().unwrap().to_owned() }).collect()
}

#[test]
fn example_law_matches_the_language_agnostic_corpus() {
    let corpus: Value = serde_json::from_str(include_str!("../../../⚖️laws/🧩️plugin-consistency/🗺️taxonomy-shape/📚️examples/🧪️tests/📚️examples/🔣️.json")).unwrap();
    let never = || false;
    for case in corpus["cases"].as_array().unwrap().iter().filter(|case| case["rule"] == "policySemioArtifactExamplesBreaches" && case["defect"].is_null()) {
        let root = scratch(case["id"].as_str().unwrap());
        let files: serde_json::Map<String, Value> = case["files"].as_object().unwrap().iter().map(|(path, lines)| {
            let lines: Vec<&str> = lines.as_array().unwrap().iter().map(|line| line.as_str().unwrap()).collect();
            (path.clone(), Value::String(if lines.is_empty() { String::new() } else { format!("{}\n", lines.join("\n")) }))
        }).collect();
        materialize(&root, &Value::Object(files));
        let taxonomy = Taxonomy::load(&root).unwrap();
        let mut found: Vec<(String, String, String)> = taxonomy_shape_examples::semio_artifact_examples_breaches(&root, &taxonomy, &crates_of(&case["crates"], ""), &never).unwrap().into_iter().map(|breach| (breach.id, breach.kind.to_owned(), breach.priority.to_owned())).collect();
        let mut wanted: Vec<(String, String, String)> = case["expect"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().to_owned(), row[1].as_str().unwrap().to_owned(), row[2].as_str().unwrap().to_owned())).collect();
        found.sort();
        wanted.sort();
        assert_eq!(found, wanted, "{}", case["id"]);
        let _ = std::fs::remove_dir_all(root);
    }
}

#[test]
fn a_crate_entry_below_examples_is_not_a_dead_leaf() {
    let root = scratch("entry-leaf");
    let owner = "✏️s/🔌️plugins/🔭️alpha/🗿️artifacts/🔸️a/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples";
    let entry = format!("{owner}/🦀️.rs");
    let files = serde_json::json!({ entry.clone(): "//\n", format!("{owner}/🎬️stray/🦀️.rs"): "//\n" });
    materialize(&root, &files);
    let taxonomy = Taxonomy::load(&root).unwrap();
    let crates = [CrateRef { dir: format!("{owner}/📦️packages/🦀️rust"), lib_rel_path: entry, target_rel_paths: Vec::new(), role: "plugin".to_owned(), owner_rel: owner.to_owned(), plugin_id: "alpha".to_owned() }];
    let breaches = handcrafted_mutation::dead_example_leaf_breaches(&root, &taxonomy, &crates, &|| false, &|_| {}).unwrap();
    assert_eq!(breaches.iter().map(|breach| breach.id.clone()).collect::<Vec<_>>(), [format!("dead-example-leaf-{owner}/🎬️stray/🦀️.rs")]);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
#[ignore = "compares with a node oracle run: SEMIO_EXAMPLES_ORACLE=<json> SEMIO_EXAMPLES_ROOT=<repo> SEMIO_EXAMPLES_ARGS=list"]
fn real_repository_matches_the_oracle_run() {
    let (Ok(path), Ok(root)) = (std::env::var("SEMIO_EXAMPLES_ORACLE"), std::env::var("SEMIO_EXAMPLES_ROOT")) else { return };
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let args: Vec<String> = std::env::var("SEMIO_EXAMPLES_ARGS").unwrap_or_default().split_whitespace().map(str::to_owned).collect();
    let (code, out, err) = execute(Path::new(&root), "en", &args);
    assert_eq!(code, expected["code"].as_i64().unwrap() as i32);
    assert_eq!(out, strings(&expected["out"]));
    assert_eq!(err.iter().filter(|line| !line.contains("scanned")).cloned().collect::<Vec<_>>(), strings(&expected["err"]).iter().map(|line| native_wording(line)).collect::<Vec<_>>());
}

#[test]
fn a_crate_without_an_entry_file_is_a_breach_not_an_abort() {
    let root = scratch("unresolved-entry");
    let owner = "✏️s/🔌️plugins/🧪️demo";
    let files = serde_json::json!({ format!("{owner}/📦️packages/🦀️rust/Cargo.toml"): "[package]\nname = \"demo\"\n\n[package.metadata.semio]\nrole = \"plugin\"\nid = \"demo\"\n" });
    materialize(&root, &files);
    let (code, _, err) = execute(&root, "en", &["verify".to_owned()]);
    assert_eq!(code, 1);
    assert_eq!(err[0], format!("[examples.verify] high taxonomy/crate-entry: \"{owner}/📦️packages/🦀️rust\" declares no Rust entry file the repository contains"));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn crate_entry_law_matches_the_language_agnostic_corpus() {
    let corpus: Value = serde_json::from_str(include_str!("../../../⚖️laws/🧩️plugin-consistency/🗺️taxonomy-shape/📚️examples/🧪️tests/📚️examples/🔣️.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap().iter().filter(|case| case["rule"] == "policyCrateEntryBreaches") {
        let crates: Vec<CrateRef> = case["crates"].as_array().unwrap().iter().map(|row| CrateRef { dir: row["dir"].as_str().unwrap().to_owned(), lib_rel_path: row["libRelPath"].as_str().unwrap().to_owned(), target_rel_paths: Vec::new(), role: "plugin".to_owned(), owner_rel: row["ownerRel"].as_str().unwrap().to_owned(), plugin_id: row["pluginId"].as_str().unwrap().to_owned() }).collect();
        let mut found: Vec<(String, String, String)> = taxonomy_shape_examples::crate_entry_breaches(&crates).into_iter().map(|breach| (breach.id, breach.kind.to_owned(), breach.priority.to_owned())).collect();
        let mut wanted: Vec<(String, String, String)> = case["expect"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().to_owned(), row[1].as_str().unwrap().to_owned(), row[2].as_str().unwrap().to_owned())).collect();
        found.sort();
        wanted.sort();
        assert_eq!(found, wanted, "{}", case["id"]);
    }
}
