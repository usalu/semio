use super::collation::byte_cmp;
use super::owner_markers::{is_discovery_skip_directory, strip_emoji};
use std::cmp::Ordering;

#[test]
fn strip_emoji_keeps_ascii_only() {
    assert_eq!(strip_emoji("✒️writer"), "writer");
    assert_eq!(strip_emoji("🗣️dsl-2"), "dsl-2");
}

#[test]
fn skip_directories_match_the_typescript_set() {
    for name in ["node_modules", "target", "target-x1", "target-a-b", "🗑️generated", "client"] { assert!(is_discovery_skip_directory(name), "{name}"); }
    for name in ["targets", "target-", "target-A", "src", "📦️packages"] { assert!(!is_discovery_skip_directory(name), "{name}"); }
}

#[test]
#[ignore = "compares with a node oracle run: SEMIO_DISCOVERY_ORACLE=<json> SEMIO_DISCOVERY_ROOT=<repo>"]
fn real_repository_packages_match_the_oracle_run() {
    use super::repository_scan::discover_packages;
    use super::taxonomy::Taxonomy;
    let (Ok(path), Ok(root)) = (std::env::var("SEMIO_DISCOVERY_ORACLE"), std::env::var("SEMIO_DISCOVERY_ROOT")) else { return };
    let expected: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let root = std::path::Path::new(&root);
    let taxonomy = Taxonomy::load(root).unwrap();
    let found = discover_packages(root, &taxonomy, &|| false, &|_| {}).unwrap();
    let actual: Vec<serde_json::Value> = found.iter().map(|p| serde_json::json!({"ownerRel": p.owner_rel, "lang": p.lang, "target": p.target, "packageRel": p.package_rel, "manifestPath": p.manifest_path, "role": p.role, "id": p.id, "area": p.area})).collect();
    let expected = expected.as_array().unwrap();
    let known: std::collections::HashSet<&str> = expected.iter().filter_map(|row| row["manifestPath"].as_str()).collect();
    let actual: Vec<serde_json::Value> = actual.into_iter().filter(|row| row["manifestPath"].as_str().is_some_and(|path| known.contains(path))).collect();
    for (index, (a, e)) in actual.iter().zip(expected).enumerate() { assert_eq!(a, e, "row {index}"); }
    assert_eq!(actual.len(), expected.len());
}

#[test]
fn byte_order_matches_the_typescript_oracle_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let expected: Vec<String> = fixture["sorted"].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect();
    let mut actual: Vec<String> = expected.iter().rev().cloned().collect();
    actual.sort_by(|a, b| byte_cmp(a, b));
    assert_eq!(actual, expected);
    for pair in fixture["pairs"].as_array().unwrap() {
        let order = match byte_cmp(pair["left"].as_str().unwrap(), pair["right"].as_str().unwrap()) { Ordering::Less => -1, Ordering::Equal => 0, Ordering::Greater => 1 };
        assert_eq!(order, pair["order"].as_i64().unwrap(), "{pair}");
    }
}

#[test]
fn visibility_hides_ignored_paths_and_shows_everything_outside_git() {
    use super::visibility::Visibility;
    let base = std::env::temp_dir().join(format!("semio-visibility-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("kept/deep")).unwrap();
    std::fs::create_dir_all(base.join("ignored")).unwrap();
    std::fs::write(base.join("kept/deep/file.txt"), "x").unwrap();
    std::fs::write(base.join("ignored/file.txt"), "x").unwrap();
    std::fs::write(base.join(".gitignore"), "ignored/\n").unwrap();
    let outside = Visibility::load(&base);
    assert!(outside.visible("ignored", true) && outside.visible("anything", false));
    assert!(std::process::Command::new("git").arg("init").arg("-q").current_dir(&base).status().unwrap().success());
    let inside = Visibility::load(&base);
    assert!(inside.visible("kept", true) && inside.visible("kept/deep", true) && inside.visible("kept/deep/file.txt", false));
    assert!(!inside.visible("ignored", true) && !inside.visible("ignored/file.txt", false) && !inside.visible("missing", true));
    std::fs::remove_dir_all(&base).unwrap();
}

#[test]
#[ignore = "walks the whole repository: SEMIO_SCAN_ROOT=<repo> SEMIO_SCAN_OUT=<dir> receives packages.json and problems.json for the oracle comparison"]
fn real_repository_scan_dump() {
    use super::repository_scan::scan_repository;
    use super::taxonomy::Taxonomy;
    let (Ok(root), Ok(out)) = (std::env::var("SEMIO_SCAN_ROOT"), std::env::var("SEMIO_SCAN_OUT")) else { return };
    let root = std::fs::canonicalize(root).unwrap();
    let taxonomy = Taxonomy::load(&root).unwrap();
    let scanned = scan_repository(&root, &taxonomy, &|| false, &|_| {}).unwrap();
    let packages: Vec<serde_json::Value> = scanned.packages.iter().map(|p| serde_json::json!({"ownerRel": p.owner_rel, "lang": p.lang, "target": p.target, "packageRel": p.package_rel, "manifestPath": p.manifest_path, "role": p.role, "id": p.id, "area": p.area})).collect();
    let mut problems: Vec<(String, serde_json::Value)> = scanned.problems.iter().map(|p| (format!("{}\0{}\0{}", p.path, p.kind, p.message), serde_json::json!({"kind": p.kind, "path": p.path, "message": p.message}))).collect();
    problems.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(std::path::Path::new(&out).join("packages.json"), serde_json::to_string_pretty(&packages).unwrap()).unwrap();
    std::fs::write(std::path::Path::new(&out).join("problems.json"), serde_json::to_string_pretty(&problems.into_iter().map(|row| row.1).collect::<Vec<_>>()).unwrap()).unwrap();
}

/// 🧪️ Replays synthetic package trees against the TypeScript oracle: packages and sorted problems must match exactly.
/// @see ../🧫️fixtures/🔭️scan.json
#[test]
fn synthetic_scan_matches_the_typescript_oracle() {
    use super::repository_scan::scan_repository;
    use super::taxonomy::{Taxonomy, TAXONOMY_PATH};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔭️scan.json")).unwrap();
    let library = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let taxonomy_text = std::fs::read_to_string(library.join("🔣️taxonomy.json")).unwrap();
    let policy_text = std::fs::read_to_string(library.join("⚡️caching/🔣️policy.json")).unwrap();
    let taxonomy = Taxonomy::from_documents(serde_json::from_str(&taxonomy_text).unwrap(), &serde_json::from_str(&policy_text).unwrap());
    assert!(TAXONOMY_PATH.ends_with("🔣️taxonomy.json"));
    for (name, case) in fixture["cases"].as_object().unwrap() {
        let root = std::fs::canonicalize(std::env::temp_dir()).unwrap().join(format!("semio-scan-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (relative, text) in case["files"].as_object().unwrap() {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text.as_str().unwrap()).unwrap();
        }
        for binary in case["binary"].as_array().unwrap() {
            let path = root.join(binary["path"].as_str().unwrap());
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, binary["bytes"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect::<Vec<u8>>()).unwrap();
        }
        let scanned = scan_repository(&root, &taxonomy, &|| false, &|_| {}).unwrap();
        let packages: Vec<serde_json::Value> = scanned.packages.iter().map(|p| serde_json::json!({"ownerRel": p.owner_rel, "lang": p.lang, "target": p.target, "packageRel": p.package_rel, "manifestPath": p.manifest_path, "role": p.role, "id": p.id, "area": p.area})).collect();
        let mut problems: Vec<(String, serde_json::Value)> = scanned.problems.iter().map(|p| (format!("{}\0{}\0{}", p.path, p.kind, p.message), serde_json::json!({"kind": p.kind, "path": p.path, "message": p.message}))).collect();
        problems.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        let problems: Vec<serde_json::Value> = problems.into_iter().map(|row| row.1).collect();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(serde_json::Value::Array(packages), case["packages"], "{name} packages");
        assert_eq!(serde_json::Value::Array(problems), case["problems"], "{name} problems");
    }
}
