//! 🧪️ Grouped discovery and first-owner index conformance.
use super::*;
use serde_json::{json, Value};

#[test]
fn nested_technology_markers_own_module_bundles() {
    let data: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/grouped-bundles.json")).unwrap();
    let temp = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let root = temp.join(format!("gb-{}", std::process::id()));
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }
    let _scratch = Scratch(root.clone());
    for row in data["entries"].as_array().unwrap() {
        let path = root.join(row["path"].as_str().unwrap());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, row["content"].as_str().unwrap()).unwrap();
    }
    let codebase = Codebase::new(&root);
    assert_eq!(json!(codebase.technologies().iter().map(|technology| &technology.name).collect::<Vec<_>>()), data["technologies"]);
    assert_eq!(json!(codebase.bundles().iter().map(|bundle| json!({"name":bundle.name,"root":bundle.root,"kind":bundle.kind,"sourceRoot":bundle.source_root,"tags":bundle.tags})).collect::<Vec<_>>()), data["bundles"]);
    for row in data["lookup"].as_array().unwrap() {
        let path = row["path"].as_str().unwrap();
        let expected = codebase.bundles().into_iter().find(|bundle| Some(bundle.name.as_str()) == row["name"].as_str()).map(|bundle| codebase.bundle_id(&bundle));
        assert_eq!(codebase.bundle_id_by_path(path), expected, "{path}");
        assert_eq!(json!(codebase.bundle_by_path(row["path"].as_str().unwrap()).map(|bundle| bundle.name)), row["name"]);
    }
    for case in data["selection"].as_array().unwrap() {
        let flags = |key: &str| case[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let bundles = codebase.bundles();
        let roots = codebase.bundles_with_file_kinds(&bundles, &flags("include"), &flags("exclude"));
        let names: Vec<_> = bundles.into_iter().filter(|bundle| roots.contains(&bundle.root)).map(|bundle| bundle.name).collect();
        assert_eq!(json!(names), case["expected"]);
    }
    let child = data["lookup"][2]["path"].as_str().unwrap();
    assert!(codebase.bundle_id_by_path(child).unwrap().replace('\u{fe0f}', "").starts_with("🔬nested"));
    let mut technologies = codebase.technologies();
    let bundles = technologies[0].bundles.as_mut().unwrap();
    let mut duplicate = bundles[0].clone();
    duplicate.name = "repo/duplicate".into();
    bundles.push(duplicate);
    let index = TechnologyInventory::new(technologies);
    assert_eq!(index.owner(data["lookup"][0]["path"].as_str().unwrap()).unwrap().name, "repo/cli");
}
