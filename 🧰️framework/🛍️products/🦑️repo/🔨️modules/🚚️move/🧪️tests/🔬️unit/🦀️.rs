use super::*;

#[test]
fn casings_cover_upper_title_and_lower() {
    assert_eq!(apply_rename_casings("MODEL Model model", "model", "representation"), "REPRESENTATION Representation representation");
}

#[test]
fn rename_moves_deepest_paths_first() {
    let workspace = Workspace::new().with_file("model/model.ts", "const model = 1;\n").with_directory("model");
    let plan = plan_rename(&workspace, "model", "shape", "").expect("plan");
    let moves: Vec<&Change> = plan.changes.iter().filter(|c| matches!(c, Change::Move { .. })).collect();
    assert_eq!(moves.first(), Some(&&Change::Move { from: "model/model.ts".to_string(), to: "model/shape.ts".to_string() }));
    assert_eq!(moves.last(), Some(&&Change::Move { from: "model".to_string(), to: "shape".to_string() }));
}

#[test]
fn workspace_applies_a_directory_move() {
    let mut workspace = Workspace::new().with_file("a/b/c.txt", "x");
    workspace.apply(&Change::Move { from: "a".to_string(), to: "z".to_string() }).expect("move");
    assert_eq!(workspace.file("z/b/c.txt"), Some("x"));
    assert!(!workspace.exists("a/b/c.txt"));
}

#[test]
fn section_move_rewrites_both_markers() {
    let content = "// #region 🔖️Alpha\nconst a = 1;\n// #endregion 🔖️Alpha\n";
    let workspace = Workspace::new().with_file("x.ts", content);
    let plan = plan_section_move(&workspace, "x.ts", "Alpha", "Beta").expect("plan");
    match &plan.changes[0] {
        Change::Write { content, .. } => assert_eq!(content, "// #region 🔖️Beta\nconst a = 1;\n// #endregion 🔖️Beta\n"),
        other => panic!("unexpected change {other:?}"),
    }
}

fn sealed_workspace(sealed: &[&str]) -> Workspace {
    let mut contracts = vec![r#""gone":{"path":"history/retired.json","retired":{"ticket":"2026/01/01/SEAL-PROBE","reason":"ticket-close-generated-output-removed"}}"#.to_string()];
    contracts.extend(sealed.iter().enumerate().map(|(index, path)| format!(r#""sealed-{index}":{{"path":"{path}"}}"#)));
    let taxonomy = format!(r#"{{"frozenCoordinateEvidenceContracts":{{{}}},"frozenMarkdownCoordinateEvidenceContracts":{{}}}}"#, contracts.join(","));
    Workspace::new()
        .with_file(SEALED_TAXONOMY_PATH, &taxonomy)
        .with_file("history/sealed.json", "model\n")
        .with_file("history/retired.json", "model\n")
        .with_file("model/model.ts", "model\n")
}

#[test]
fn rename_keeps_sealed_evidence_bytes() {
    let mut workspace = sealed_workspace(&["history/sealed.json"]);
    let plan = plan_rename(&workspace, "model", "shape", "history").expect("plan");
    assert_eq!((plan.stats["filesChanged"], plan.stats["filesSealed"]), (1, 1));
    execute(&plan, &mut workspace).expect("apply");
    assert_eq!((workspace.file("history/sealed.json"), workspace.file("history/retired.json")), (Some("model\n"), Some("shape\n")));
}

#[test]
fn rename_refuses_to_relocate_sealed_evidence() {
    let workspace = sealed_workspace(&["model/model.ts"]);
    assert_eq!(plan_rename(&workspace, "model", "shape", ""), Err(MoveError("Rename would relocate digest-sealed evidence: model/model.ts".to_string())));
}

#[test]
fn moves_refuse_sealed_evidence() {
    let workspace = sealed_workspace(&["history/sealed.json"]);
    let refusal = Err(MoveError("Refusing to move digest-sealed evidence: history/sealed.json".to_string()));
    assert_eq!(plan_folder_move(&workspace, "history", "archive"), refusal);
    assert_eq!(plan_file_move(&workspace, "history/sealed.json", "history/moved.json"), refusal);
    assert!(plan_file_move(&workspace, "history/retired.json", "history/moved.json").is_ok());
}

fn scratch(label: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("move-guard-{label}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn the_workspace_digests_are_the_sha256_of_the_files_it_read() {
    let workspace = Workspace::new().with_file("a.txt", "one").with_directory("d");
    assert_eq!(workspace.digests().get("a.txt").map(String::as_str), Some("7692c3ad3540bb803c020b3aee66cd8887123234ea0c6e7143c0add73ff431ed"));
    assert_eq!(workspace.digests().len(), 1);
}

#[test]
fn an_executor_that_expects_the_read_refuses_a_whole_file_write_over_newer_content() {
    let root = scratch("write");
    std::fs::write(root.join("a.txt"), "one").unwrap();
    let read = Workspace::new().with_file("a.txt", "one");
    let write = Change::Write { path: "a.txt".to_string(), content: "derived from one".to_string() };
    std::fs::write(root.join("a.txt"), "two written meanwhile").unwrap();
    let refused = FileSystemExecutor::expecting(&root, read.digests()).apply(&write).unwrap_err();
    assert!(refused.0.starts_with("stale-read: a.txt changed since the plan read it") && refused.0.contains(" / "), "{}", refused.0);
    assert_eq!(std::fs::read_to_string(root.join("a.txt")).unwrap(), "two written meanwhile");
    std::fs::write(root.join("a.txt"), "one").unwrap();
    FileSystemExecutor::expecting(&root, read.digests()).apply(&write).unwrap();
    assert_eq!(std::fs::read_to_string(root.join("a.txt")).unwrap(), "derived from one");
}

#[test]
fn an_expecting_executor_refuses_an_existing_file_the_plan_never_read_and_a_vanished_one_but_creates_new_files() {
    let root = scratch("unread");
    std::fs::write(root.join("b.txt"), "appeared meanwhile").unwrap();
    let read = Workspace::new().with_file("gone.txt", "was here");
    let mut executor = FileSystemExecutor::expecting(&root, read.digests());
    let unread = executor.apply(&Change::Write { path: "b.txt".to_string(), content: "plan".to_string() }).unwrap_err();
    assert!(unread.0.starts_with("stale-read: b.txt exists but the plan never read it"), "{}", unread.0);
    let vanished = executor.apply(&Change::Delete { path: "gone.txt".to_string() }).unwrap_err();
    assert!(vanished.0.starts_with("stale-read: gone.txt vanished"), "{}", vanished.0);
    executor.apply(&Change::Write { path: "new/c.txt".to_string(), content: "fresh".to_string() }).unwrap();
    assert_eq!(std::fs::read_to_string(root.join("new").join("c.txt")).unwrap(), "fresh");
    FileSystemExecutor::new(&root).apply(&Change::Write { path: "b.txt".to_string(), content: "unguarded".to_string() }).unwrap();
}
