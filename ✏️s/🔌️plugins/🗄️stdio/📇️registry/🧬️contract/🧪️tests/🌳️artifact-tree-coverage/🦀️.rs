//! 🌳️ Every stdio editor declares the artifact tab and answers its body with the artifact tree kit; no stdio source builds an artifact panel by hand.

use std::path::{Path, PathBuf};

fn rust_sources(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !matches!(name.as_str(), "target" | "node_modules" | "🧪️tests") {
                rust_sources(&path, found);
            }
        } else if name.ends_with(".rs") {
            found.push(path);
        }
    }
}

#[test]
fn every_stdio_editor_declares_and_renders_the_artifact_tree() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../../🗿️artifacts");
    let mut sources = Vec::new();
    rust_sources(&root, &mut sources);
    let mut editors = 0;
    let mut report = Vec::new();
    for path in sources {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        if !text.contains("Editor::builder") {
            continue;
        }
        editors += 1;
        let declares = text.contains("snapshot_edit_commands_with") || text.contains("artifact_tree_with");
        let renders = text.contains("ARTIFACT_TREE_BODY_KEY =>") || text.contains("== editing::ARTIFACT_TREE_BODY_KEY");
        let proven = text.contains("check_artifact_tree_contract") && text.contains("artifact_app_laws::assert_artifact_panel_tree");
        if !(declares && renders && proven) {
            report.push(format!("{}: declares={declares} renders={renders} compiled-check={proven}", path.display()));
        }
    }
    assert!(editors >= 80, "expected the stdio editors, found {editors}");
    assert!(report.is_empty(), "editors without the artifact tree:\n{}", report.join("\n"));
}

#[test]
fn no_stdio_source_hosts_a_hand_built_artifact_panel() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../../🗿️artifacts");
    let mut sources = Vec::new();
    rust_sources(&root, &mut sources);
    let hand_built: Vec<String> = sources.into_iter().filter(|path| path.components().any(|part| part.as_os_str() == "📌️panels")).map(|path| path.display().to_string()).collect();
    assert!(hand_built.is_empty(), "stdio artifacts take their artifact tab from the shared kit: {hand_built:?}");
}
