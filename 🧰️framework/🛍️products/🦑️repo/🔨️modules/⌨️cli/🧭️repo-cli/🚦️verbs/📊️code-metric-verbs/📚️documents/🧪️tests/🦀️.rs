//! 📚 Public domain dispatch against the shared document fixtures.

use serde_json::Value;
use std::{fs, path::Path};

fn generate(root: &Path, kind: &str) -> String {
    let args = ["--repo", root.to_str().unwrap(), "--language=en", "technology", "Drawing", "generate", kind].map(String::from);
    let mut errors = Vec::new();
    assert_eq!(super::run_with(&args, &mut Vec::new(), &mut errors, false), 0, "{}", String::from_utf8_lossy(&errors));
    let filename = match kind {
        "docs" => "DOCS.md",
        "requirements" => "SPECS.md",
        "todos" => "TODOS.md",
        _ => unreachable!(),
    };
    fs::read_to_string(root.join("draw").join(filename)).unwrap()
}

#[test]
fn technology_documents_follow_the_shared_fixtures() {
    let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    let root = parent.join(format!("doc-{}", std::process::id()));
    fs::create_dir_all(&parent).unwrap();
    fs::create_dir(&root).unwrap();
    for corpus in [include_str!("documents.json"), include_str!("todos.json")] {
        let data: Value = serde_json::from_str(corpus).unwrap();
        for (path, content) in data["files"].as_object().unwrap() {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content.as_str().unwrap()).unwrap();
        }
        if let Some(outputs) = data["outputs"].as_object() {
            for (kind, rows) in outputs {
                let text = generate(&root, kind);
                let summaries: Vec<_> =
                    text.split("\n## [").skip(1).map(|section| section.split_once("\n\n").unwrap().1.lines().next().unwrap()).collect();
                let expected: Vec<_> = rows.as_array().unwrap().iter().skip(1).map(|row| row.as_str().unwrap()).collect();
                assert_eq!(summaries, expected);
            }
        } else {
            let text = generate(&root, "todos");
            let entries: Vec<_> = text.lines().filter_map(|line| line.strip_prefix("### TODO: ")).collect();
            let expected: Vec<_> = data["expected"].as_array().unwrap().iter().map(|row| row[1].as_str().unwrap()).collect();
            assert_eq!(entries, expected);
        }
    }
    fs::remove_dir_all(root).unwrap();
}
