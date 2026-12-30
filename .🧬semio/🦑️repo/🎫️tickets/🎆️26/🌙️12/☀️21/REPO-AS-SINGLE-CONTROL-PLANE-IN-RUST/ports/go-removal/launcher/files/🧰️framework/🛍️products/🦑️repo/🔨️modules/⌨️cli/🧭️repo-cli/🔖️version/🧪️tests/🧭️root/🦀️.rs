//! 🧭️ Root discovery, root spelling and start selection over the shared launcher cases.
use super::*;

const CORPUS: &str = include_str!("../../../../../../../../🔨️modules/🏃️process/🧭️routing/🏠️workspace/🧪️tests/🧫️fixtures/🔣️.json");
const CASES: &str = include_str!("../../../../../🚀️launcher/🧪️tests/🧫️fixtures/🧭️root-contract/🔣️.json");

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = base.join(format!("root-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn deep(&self) -> PathBuf { (0..32).fold(self.0.clone(), |path, _| path.join("a")) }
}

impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn every_shared_corpus_tree_resolves_its_nearest_root_or_is_refused() {
    let corpus: Value = serde_json::from_str(CORPUS).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let scratch = Scratch::new(id);
        let base = scratch.deep();
        let start = base.join(row["start"].as_str().unwrap());
        fs::create_dir_all(&start).unwrap();
        for (name, content) in row["files"].as_object().unwrap() {
            let file = base.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, content.as_str().unwrap()).unwrap();
        }
        let found = paired_root(&start);
        if id.starts_with("malformed") {
            let refusal = found.expect_err(id);
            assert!(refusal.contains("is not valid JSON") && refusal.contains("ist kein gültiges JSON"), "{id}: {refusal}");
            continue;
        }
        let expected = row["expected"].as_str().map(|relative| if relative == "." { base.clone() } else { base.join(relative) });
        assert_eq!(found.unwrap(), expected.as_deref(), "{id}");
        if expected.is_none() {
            let refusal = required_root(&start).unwrap_err();
            assert!(refusal.contains("No repository found") && refusal.contains("Kein Repository gefunden"), "{id}: {refusal}");
        }
    }
}

#[test]
fn every_final_path_takes_its_ordinary_spelling() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    for row in cases["finalPaths"].as_array().unwrap() {
        let spelled = semio_framework_repo_launcher_workspaces::windows_spelling(Path::new(row["final"].as_str().unwrap()));
        assert_eq!(spelled, row["spelling"].as_str().map(PathBuf::from), "{row}");
    }
}

#[test]
fn every_shared_environment_chooses_its_start() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    for row in cases["starts"].as_array().unwrap() {
        let env = |name: &str| row["environment"][name].as_str().map(str::to_owned);
        let expected = if row["environment"].as_object().unwrap().is_empty() {
            std::env::current_dir().unwrap()
        } else {
            std::path::absolute(row["want"].as_str().unwrap()).unwrap()
        };
        assert_eq!(start_directory(&env).unwrap(), expected, "{}", row["name"]);
    }
}
