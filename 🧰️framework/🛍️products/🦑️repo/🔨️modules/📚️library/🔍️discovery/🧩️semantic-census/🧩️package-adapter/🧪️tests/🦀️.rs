//! 🧪️ Language-agnostic package-adapter fixtures produced by the TypeScript implementation over synthetic repositories built from the
//! current JCO package, replayed with identical output, errors and resulting adapter bytes.
//! @see ../🧫️fixtures/🔣️.json

use super::{execute, run};
use semio_framework_repo_command_context::Context;
use semio_framework_repo_discovery::{taxonomy::{Taxonomy, TAXONOMY_PATH}, Stop};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn library() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }

fn fixture() -> Value { serde_json::from_str(&std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧩️package-adapter/🧫️fixtures/🔣️.json")).unwrap()).unwrap() }

fn documents() -> (Value, Value) {
    let read = |path: &str| serde_json::from_str(&std::fs::read_to_string(library().join(path)).unwrap()).unwrap();
    (read("🔣️taxonomy.json"), read("⚡️caching/🔣️policy.json"))
}

fn patch(document: &mut Value, patch: &Value) {
    let keys: Vec<&str> = patch["path"].as_array().unwrap().iter().map(|key| key.as_str().unwrap()).collect();
    let (last, parents) = keys.split_last().unwrap();
    let node = parents.iter().fold(&mut *document, |node, key| &mut node[*key]);
    if patch["delete"] == true { node.as_object_mut().unwrap().remove(*last); } else { node[*last] = patch["value"].clone(); }
}

fn write(root: &Path, relative: &str, text: &str) {
    let target = root.join(relative);
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(target, text).unwrap();
}

fn materialize(name: &str, fixture: &Value, case: &Value) -> (PathBuf, Taxonomy) {
    let root = std::fs::canonicalize(std::env::temp_dir()).unwrap().join(format!("semio-adapter-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let mut files: Vec<(String, String)> = fixture["base"].as_object().unwrap().iter().map(|(path, text)| (path.clone(), text.as_str().unwrap().to_owned())).collect();
    for (path, text) in case["files"].as_object().unwrap() { files.retain(|(known, _)| known != path); files.push((path.clone(), text.as_str().unwrap().to_owned())); }
    for removed in case["removed"].as_array().unwrap() { files.retain(|(known, _)| Some(known.as_str()) != removed.as_str()); }
    for (path, text) in &files { write(&root, path, text); }
    #[cfg(unix)]
    for (path, target) in case["symlinks"].as_object().unwrap() {
        std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(target.as_str().unwrap(), root.join(path)).unwrap();
    }
    let (mut taxonomy, policy) = documents();
    let catalog_path = fixture["catalogPath"].as_str().unwrap();
    if case["keepDigest"] != true {
        if let Some((_, text)) = files.iter().find(|(path, _)| path == catalog_path) {
            taxonomy["semanticPackageProjectionContracts"]["nested-cargo-packages-v1"]["authorityCatalogSha256"] = Value::from(semio_framework_hash::sha256_hex(text.as_bytes()));
        }
    }
    for entry in case["patches"].as_array().unwrap() { patch(&mut taxonomy, entry); }
    write(&root, TAXONOMY_PATH, &taxonomy.to_string());
    write(&root, &TAXONOMY_PATH.replace("🔣️taxonomy.json", "⚡️caching/🔣️policy.json"), &policy.to_string());
    (root, Taxonomy::from_documents(taxonomy, &policy))
}

#[test]
fn modes_errors_and_adapter_bytes_match_the_typescript_oracle() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["id"].as_str().unwrap();
        if cfg!(not(unix)) && !case["symlinks"].as_object().unwrap().is_empty() { continue; }
        let (root, taxonomy) = materialize(name, &fixture, case);
        let outcome = execute(&root, &taxonomy, case["mode"].as_str().unwrap(), &|| false, &|_| {});
        match (case["error"].as_str(), &outcome) {
            (Some(expected), Err(Stop::Failed(actual))) => assert_eq!(actual, expected, "{name}"),
            (None, Ok(actual)) => assert_eq!(actual, case["stdout"].as_str().unwrap(), "{name}"),
            (expected, actual) => panic!("{name}: expected {expected:?}, got {actual:?}"),
        }
        let adapter = root.join(fixture["adapterPath"].as_str().unwrap());
        let found = std::fs::symlink_metadata(&adapter).ok().filter(|metadata| !metadata.file_type().is_symlink()).map(|_| std::fs::read_to_string(&adapter).unwrap());
        assert_eq!(found.as_deref(), case["adapter"].as_str(), "{name} adapter file");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[test]
fn cancellation_stops_before_any_input_is_read() {
    let fixture = fixture();
    let case = &fixture["cases"][0];
    let (root, taxonomy) = materialize("cancel", &fixture, case);
    assert_eq!(execute(&root, &taxonomy, "generate", &|| true, &|_| {}), Err(Stop::Cancelled));
    assert!(!root.join(fixture["adapterPath"].as_str().unwrap()).exists());
    let _ = std::fs::remove_dir_all(&root);
}

fn invoke(root: &Path, language: &str, cancelled: bool, args: &[&str]) -> (i32, String, String) {
    let stop = move || cancelled;
    let context = Context { root, language, cancelled: &stop };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let code = run(&context, &args, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn command_reports_progress_cancellation_and_errors_in_both_languages() {
    let fixture = fixture();
    let (root, _) = materialize("command", &fixture, &fixture["cases"][0]);
    let (code, out, err) = invoke(&root, "en", false, &["package-adapter"]);
    assert_eq!((code, out.as_str(), err.as_str()), (0, fixture["cases"][0]["stdout"].as_str().unwrap(), ""));
    assert_eq!(invoke(&root, "de", true, &["package-adapter"]), (130, String::new(), "[generate taxonomy] Abgebrochen.\n".to_owned()));
    assert_eq!(invoke(&root, "en", true, &["package-adapter", "check"]).2, "[generate taxonomy] Cancelled.\n");
    let (code, _, err) = invoke(&root, "en", false, &["package-adapter", "publish"]);
    assert_eq!((code, err.as_str()), (1, "[generate taxonomy package-adapter] Package adapter mode must be preview, generate, or check\n"));
    let _ = std::fs::remove_dir_all(&root);
    let empty = std::env::temp_dir().join(format!("semio-adapter-empty-{}", std::process::id()));
    std::fs::create_dir_all(&empty).unwrap();
    let (code, _, err) = invoke(&empty, "de", false, &["package-adapter"]);
    assert_eq!(code, 1);
    assert!(err.starts_with("[generate taxonomy package-adapter] [taxonomy] cannot read"), "{err}");
    let _ = std::fs::remove_dir_all(&empty);
}
