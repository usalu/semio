//! 🧪️ Verifies the canonical Go overlay against portable local replacement declarations.

use super::{inventory, Limits, CANCELLED};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const FIXTURE: &str = include_str!("../../../../../🧪️testing/🐹️go-plan/🧪️tests/🔗️replacements/🔣️.json");

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

fn limits() -> Limits {
    Limits { entries: 128, modules: 8, header: 4096, headers: 32768, path_units: 256 }
}

#[test]
fn native_go_inventory_maps_local_replacement_members() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let work = artifacts.join(format!("gomod-{}-{stamp}", std::process::id()));
    fs::create_dir(&work).unwrap();
    let scratch = Scratch(work.canonicalize().unwrap());
    let layout = json!({
        "testsDirectory": "tests", "implementationFilename": "file.go", "packagesDirectory": "packages", "languageDirectory": "go",
        "opaqueDirectoryNames": ["fixtures", "oracles", "packages"], "sourceDirectoryNames": ["member"],
    });
    let paths = vec!["subject/go.mod".to_owned(), "subject/root.go".to_owned()];
    let member = fixture["memberVirtual"].as_str().unwrap();
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let label = case["name"].as_str().unwrap();
        let root = scratch.0.join(index.to_string());
        fs::create_dir_all(root.join("subject")).unwrap();
        fs::write(root.join("subject/go.mod"), format!("module example.test/subject\n\n{}\n", case["declaration"].as_str().unwrap())).unwrap();
        fs::write(root.join("subject/root.go"), "package subject\n").unwrap();
        let mut expected = json!([]);
        let mut expected_paths = paths.clone();
        if let Some(directory) = case["directory"].as_str() {
            let dependency = root.join(directory);
            fs::create_dir_all(dependency.join("member")).unwrap();
            fs::write(dependency.join("go.mod"), "module example.test/dependency\n").unwrap();
            fs::write(dependency.join("member/file.go"), "package dependency\n").unwrap();
            let target = format!("{directory}/{member}");
            expected_paths.push(target.clone());
            expected = json!([[target, format!("{directory}/member/file.go")]]);
        }
        let (observed_paths, observed) = inventory(&root, paths.clone(), &layout, limits(), &|| false).unwrap();
        assert_eq!(observed, expected, "{label}");
        assert_eq!(observed_paths, expected_paths, "{label}");
        assert_eq!(inventory(&root, paths.clone(), &layout, limits(), &|| true).unwrap_err(), CANCELLED, "{label}");
    }
}

#[test]
fn the_bounded_go_suite_matches_the_canonical_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../🧪️testing/🐹️go-plan/🧪️tests/🪆️suite/🔣️.json")).unwrap();
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let scratch = artifacts.join(format!("suite-{}-{stamp}", std::process::id()));
    fs::create_dir(&scratch).unwrap();
    let scratch = Scratch(scratch.canonicalize().unwrap());
    let limits = || Limits { entries: 2048, modules: 8, header: 4096, headers: 32768, path_units: 256 };
    let mut files: Vec<_> = fixture["files"].as_object().unwrap().iter().collect();
    for order in fixture["checks"]["fileOrders"].as_array().unwrap() {
        let root = scratch.0.join(order.as_str().unwrap());
        let module = root.join(fixture["module"].as_str().unwrap());
        for (coordinate, text) in &files {
            let path = root.join(coordinate);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text.as_str().unwrap()).unwrap();
        }
        let layout = &fixture["layout"];
        let plan = super::suite(&root, &module, layout, limits(), &|| false).unwrap();
        assert_eq!(serde_json::to_value(plan).unwrap(), fixture["expected"]);
        let dependency = fixture["checks"]["discardedDependencyTest"]["module"].as_str().unwrap();
        assert_eq!(super::suite(&root, &root.join(dependency), layout, limits(), &|| false).unwrap_err(), super::unavailable());
        let steps = std::cell::Cell::new(0);
        let after = fixture["checks"]["cancel"]["afterPolls"].as_u64().unwrap();
        let stopped = || { let n = steps.get(); steps.set(n + 1); n >= after };
        assert_eq!(super::suite(&root, &module, layout, limits(), &stopped).unwrap_err(), CANCELLED);
        assert_eq!(super::suite(&root, &module, layout, Limits { path_units: fixture["checks"]["limits"]["pathUnits"].as_u64().unwrap() as usize, ..limits() }, &|| false).unwrap_err(), super::unavailable());
        assert_eq!(super::suite(&root, &module, layout, Limits { entries: fixture["checks"]["limits"]["entries"].as_u64().unwrap() as usize, ..limits() }, &|| false).unwrap_err(), super::unavailable());
        let mut invalid = layout.clone();
        invalid["testsDirectory"] = json!("member");
        assert_eq!(super::suite(&root, &module, &invalid, limits(), &|| false).unwrap_err(), super::unavailable());
        let manifest = module.join("go.mod");
        let replacements = fs::read(&manifest).unwrap();
        fs::write(&manifest, "module example.test/suite\n").unwrap();
        assert_eq!(super::suite(&module, &module, layout, limits(), &|| false).unwrap_err(), super::unavailable());
        fs::write(manifest, replacements).unwrap();
        #[cfg(unix)]
        {
            let alias = root.join("alias");
            std::os::unix::fs::symlink(&module, &alias).unwrap();
            assert_eq!(super::suite(&root, &alias, layout, limits(), &|| false).unwrap_err(), super::unavailable());
        }
        fs::create_dir(module.join("fresh")).unwrap();
        fs::write(module.join("fresh/ordinary.go"), "package fresh\n").unwrap();
        let fresh = super::suite(&root, &module, layout, limits(), &|| false).unwrap();
        assert!(fresh.packages.iter().any(|name| name == "./fresh"));
        fs::write(module.join("go.mod"), "module example.test/suite\n\nreplace example.test/dependency => ../../../../outside\n").unwrap();
        assert_eq!(super::suite(&root, &module, layout, limits(), &|| false).unwrap_err(), super::unavailable());
        files.reverse();
    }
}
