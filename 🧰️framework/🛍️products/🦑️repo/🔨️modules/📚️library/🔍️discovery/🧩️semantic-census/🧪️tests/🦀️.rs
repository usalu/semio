//! 🧪️ Language-agnostic census fixtures produced by the TypeScript implementation over synthetic repositories, replayed byte for byte.
//! @see ../🧫️fixtures/🔣️.json

use super::{run, ticket};
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_command_context::Context;
use std::path::{Path, PathBuf};

fn workspace() -> PathBuf {
    let mut at = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    while !at.join("📋️project.json").exists() { assert!(at.pop(), "workspace root not found"); }
    at
}

fn fixture() -> Json { Json::parse(&std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧫️fixtures/🔣️.json")).unwrap()).unwrap() }

fn materialize(name: &str, files: &Json) -> (PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("semio-census-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let fixture = fixture();
    let taxonomy = fixture.get("taxonomyPath").and_then(Json::as_str).unwrap().to_owned();
    let policy = fixture.get("policyPath").and_then(Json::as_str).unwrap().to_owned();
    let mut all = vec![("📋️project.json".to_owned(), fixture.get("project").and_then(Json::as_str).unwrap().to_owned())];
    all.extend([taxonomy, policy].map(|path| { let text = std::fs::read_to_string(workspace().join(&path)).unwrap(); (path, text) }));
    all.extend(files.entries().iter().map(|(path, text)| (path.clone(), text.as_str().unwrap().to_owned())));
    for (path, text) in all { let target = root.join(path); std::fs::create_dir_all(target.parent().unwrap()).unwrap(); std::fs::write(target, text).unwrap(); }
    let ticket = root.join(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/SLUG");
    std::fs::create_dir_all(&ticket).unwrap();
    (root, ticket)
}

fn invoke(root: &Path, language: &str, args: &[&str]) -> (i32, String, String) {
    let never = || false;
    let context = Context { root, language, cancelled: &never };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let code = run(&context, &args, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn census_and_duplicates_match_the_typescript_oracle() {
    for (name, case) in fixture().get("cases").unwrap().entries() {
        let (root, ticket_dir) = materialize(name, case.get("files").unwrap());
        for (operation, files) in [("census", [("📊️semantic-census.json", "census_json"), ("📓️semantic-census.md", "census_md")]), ("duplicates", [("📊️semantic-duplicates.json", "duplicates_json"), ("📓️semantic-duplicates.md", "duplicates_md")])] {
            let (code, out, err) = invoke(&root, "en", &[operation, "--ticket", "26/12/06/SLUG"]);
            assert_eq!(code, 0, "{name} {operation}: {err}");
            assert!(out.starts_with(&format!("[generate taxonomy {operation}] ")), "{out}");
            for (file, key) in files {
                let expected = case.get(key).and_then(Json::as_str).unwrap();
                assert_eq!(std::fs::read_to_string(ticket_dir.join(file)).unwrap(), expected, "{name} {file}");
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[test]
fn argument_errors_are_bilingual_and_have_no_default_language() {
    let root = workspace();
    let (code, _, err) = invoke(&root, "en", &["census"]);
    assert_eq!((code, err.trim()), (1, "[generate taxonomy census] --ticket <ticket-id> is required."));
    let (code, _, err) = invoke(&root, "de", &["duplicates"]);
    assert_eq!((code, err.trim()), (1, "[generate taxonomy duplicates] --ticket <ticket-id> ist erforderlich."));
    let (code, _, err) = invoke(&root, "en", &["bogus"]);
    assert_eq!((code, err.trim()), (1, "[generate taxonomy] expected census or duplicates, got \"bogus\"."));
    let (_, _, err) = invoke(&root, "en", &[]);
    assert_eq!(err.trim(), "[generate taxonomy] expected census or duplicates, got undefined.");
}

#[test]
fn ticket_ids_must_have_four_segments_and_exist() {
    let root = workspace();
    assert_eq!(ticket::directory(&root.to_string_lossy(), "2026/12").unwrap_err(), "[taxonomy] ticket id must be YYYY/MM/DD/TICKETSLUG, got \"2026/12\".");
    assert!(ticket::directory(&root.to_string_lossy(), "1999/01/01/NOPE").unwrap_err().contains("does not exist below"));
}

#[test]
fn cancellation_returns_the_cancelled_exit_code() {
    let (root, _) = materialize("cancel", &Json::obj());
    let always = || true;
    let context = Context { root: &root, language: "en", cancelled: &always };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&context, &["census".to_owned(), "--ticket".to_owned(), "26/12/06/SLUG".to_owned()], &mut out, &mut err);
    assert_eq!(code, 130);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
#[ignore = "walks the whole repository; set SEMIO_CENSUS_OUT to a directory to receive the four renders"]
fn repository_renders_for_comparison() {
    let out = PathBuf::from(std::env::var("SEMIO_CENSUS_OUT").expect("SEMIO_CENSUS_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let root = workspace();
    let never = || false;
    let context = Context { root: &root, language: "en", cancelled: &never };
    let census = super::analyze(&context).unwrap_or_else(|_| panic!("census failed"));
    for (name, text) in [("census.json", super::render::census_json(&census)), ("census.md", super::render::census_markdown(&census)), ("duplicates.json", super::render::duplicates_json(&census)), ("duplicates.md", super::render::duplicates_markdown(&census))] {
        std::fs::write(out.join(name), text).unwrap();
    }
}
