use super::{run_on_root, test_verb_lines_json};

#[test]
fn explicit_test_selectors_never_widen_to_workspace_scope() {
    let contract: serde_json::Value = serde_json::from_str(include_str!(
        "../🧫️fixtures/🧪️test-verb-planning/🧪️test-verb-vectors.json"
    )).unwrap();
    let snapshot = contract["snapshot"].to_string();
    let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    std::fs::create_dir_all(&parent).unwrap();
    let root = parent.join(format!("semio-test-selector-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    for row in contract["vectors"].as_array().unwrap() {
        let operands: Vec<String> = serde_json::from_value(row["operands"].clone()).unwrap();
        let plan: serde_json::Value = serde_json::from_str(&test_verb_lines_json(&snapshot, &operands).unwrap()).unwrap();
        assert_eq!(plan["lines"], row["lines"], "{}", row["id"]);
        assert_eq!(plan["problems"], row["problems"], "{}", row["id"]);
        if let Some(messages) = row["errors"].as_object() {
            for (language, message) in messages {
                let args = ["test".to_owned(), format!("--language={language}"), "--".to_owned()]
                    .into_iter().chain(operands.iter().cloned()).collect::<Vec<_>>();
                let (mut output, mut errors) = (Vec::new(), Vec::new());
                let code = run_on_root(&args, &mut output, &mut errors, false, Some(&root), false);
                assert_ne!(code, 0);
                assert!(output.is_empty());
                assert_eq!(String::from_utf8(errors).unwrap(), format!("{}\n", message.as_str().unwrap()));
            }
        }
    }
    std::fs::remove_dir(root).unwrap();
}
