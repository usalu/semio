use super::*;
use serde_json::Value;
use std::path::PathBuf;

fn fixture() -> Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap() }

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-generate-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn touch(root: &std::path::Path, relative: &str, text: &str) {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn never() -> bool { false }

#[test]
fn nextest_derivation_matches_the_typescript_oracle() {
    for row in fixture()["nextest"].as_array().unwrap() {
        assert_eq!(derived_config::derive_nextest(row["root"].as_str().unwrap(), row["scope"].as_str().unwrap()), row["expected"].as_str().unwrap(), "{row}");
    }
}

#[test]
fn dependabot_problems_follow_the_manifest_rules() {
    for row in fixture()["dependabot"].as_array().unwrap() {
        let root = scratch("dependabot");
        touch(&root, ".github/dependabot.yml", row["yaml"].as_str().unwrap());
        touch(&root, "go.work", row["go"].as_str().unwrap());
        for file in row["files"].as_array().unwrap() { touch(&root, file.as_str().unwrap(), ""); }
        let context = Context { root: &root, language: "en", cancelled: &never };
        let actual = derived_config::dependabot_problems(&root, &context).unwrap();
        let expected: Vec<&str> = row["problems"].as_array().unwrap().iter().map(|text| text.as_str().unwrap()).collect();
        assert_eq!(actual, expected, "{}", row["id"]);
        let _ = std::fs::remove_dir_all(root);
    }
}

#[test]
fn dependabot_problems_are_German_on_request() {
    let root = scratch("dependabot-de");
    touch(&root, ".github/dependabot.yml", "updates:\n  - package-ecosystem: \"cargo\"\n    directories:\n      - \"/nowhere\"\n");
    touch(&root, "go.work", "");
    let context = Context { root: &root, language: "de", cancelled: &never };
    assert_eq!(derived_config::dependabot_problems(&root, &context).unwrap(), [".github/dependabot.yml: cargo-Verzeichnis /nowhere existiert nicht"]);
    let _ = std::fs::remove_dir_all(root);
}

fn repository_root() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    while !path.join("go.work").is_file() { assert!(path.pop(), "repository root not found"); }
    path
}

#[test]
fn plugin_glue_lists_owned_subsets_and_skips_plugins_without_glue() {
    let glue = &fixture()["glue"];
    let root = scratch("glue");
    for file in glue["files"].as_array().unwrap() { touch(&root, file.as_str().unwrap(), ""); }
    let taxonomy = semio_framework_repo_discovery::taxonomy::Taxonomy::load(&repository_root()).unwrap();
    let listed = plugin_glue::subsets::list_top_level_subset_dirs(&root, &taxonomy);
    let expected: Vec<&str> = glue["subsets"].as_array().unwrap().iter().map(|item| item.as_str().unwrap()).collect();
    assert_eq!(listed, expected);
    touch(&root, "✏️s/🔌️plugins/p1/📦️packages/🦀️rust/🦀️.rs", "");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let context = Context { root: &root, language: "en", cancelled: &never };
    let code = plugin_glue::run_with(&context, &taxonomy, &[], &mut out, &mut err);
    assert_eq!(code, 0);
    let out = String::from_utf8(out).unwrap();
    for line in glue["dry"].as_array().unwrap() { assert!(out.lines().any(|candidate| candidate == line.as_str().unwrap()), "{out}"); }
    assert_eq!(String::from_utf8(err).unwrap().trim(), glue["skipped"].as_str().unwrap());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn aggregate_problems_match_the_typescript_refusal_text() {
    let aggregate = &fixture()["aggregate"];
    let paths: Vec<&str> = aggregate["files"].as_array().unwrap().iter().map(|item| item.as_str().unwrap()).collect();
    for case in aggregate["cases"].as_array().unwrap() {
        let root = scratch("aggregate");
        for path in &paths { touch(&root, path, &std::fs::read_to_string(repository_root().join(path)).unwrap()); }
        let manifest = root.join(paths[0]);
        let mut project: Value = serde_json::from_str(&std::fs::read_to_string(&manifest).unwrap()).unwrap();
        let edit = &case["edit"];
        let write = |project: &Value| std::fs::write(&manifest, serde_json::to_string_pretty(project).unwrap() + "\n").unwrap();
        match edit["kind"].as_str().unwrap() {
            "empty-dependencies" => { project["targets"][derived_config::aggregate_target()]["dependsOn"] = Value::Array(Vec::new()); write(&project); }
            "rename-owner" => { project["name"] = edit["value"].clone(); write(&project); }
            "drop-target" => { project["targets"].as_object_mut().unwrap().remove(edit["value"].as_str().unwrap()); write(&project); }
            "replace-manifest" => std::fs::write(&manifest, edit["value"].as_str().unwrap()).unwrap(),
            "remove-manifest" => std::fs::remove_file(&manifest).unwrap(),
            _ => {}
        }
        let context = Context { root: &root, language: "en", cancelled: &never };
        let actual = derived_config::aggregate_problems(&root, &context);
        let expected: Vec<String> = case["problems"].as_array().unwrap().iter().map(|text| text.as_str().unwrap().replace("<ROOT>", &root.display().to_string())).collect();
        if case["id"] == "not-json" { assert_eq!(actual.len(), 1, "{actual:?}"); } else { assert_eq!(actual, expected, "{}", case["id"]); }
        let _ = std::fs::remove_dir_all(root);
    }
}

#[test]
fn unknown_subcommands_print_the_usage_in_both_languages() {
    for (language, expected) in [("en", "usage: repo generate"), ("de", "Verwendung: repo generate")] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let root = std::env::temp_dir();
        let context = Context { root: &root, language, cancelled: &never };
        assert_eq!(run(&context, &["bogus".to_owned()], &mut out, &mut err), 1);
        assert!(String::from_utf8(err).unwrap().contains(expected));
    }
}

#[test]
fn scale_fixture_is_generated_in_process() {
    let root = scratch("scale");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let context = Context { root: &root, language: "en", cancelled: &never };
    let args: Vec<String> = ["scale-fixture", "--plugins", "2", "--extensions", "2"].map(String::from).to_vec();
    assert_eq!(run(&context, &args, &mut out, &mut err), 0);
    assert!(String::from_utf8(out).unwrap().starts_with("scale-fixture generate: 6 records (plugins=2 extensions=2 seed=1) -> "));
    let _ = std::fs::remove_dir_all(root);
}
