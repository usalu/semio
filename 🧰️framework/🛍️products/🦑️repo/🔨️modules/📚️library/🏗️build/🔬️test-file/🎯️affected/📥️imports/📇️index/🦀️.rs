//! 📇️ Reuses the checkout's affected-source index across native and script selectors.
use super::super::super::{POLICY, SUITE_SCHEMA};
use semio_framework_repo_typecheck_planner::{cache, publish_index, read_bounded};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

static TYPECHECK: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../🔬️typecheck/🔣️.json")).expect("typecheck policy"));
static CLASSIFICATION: LazyLock<String> = LazyLock::new(|| {
    let rules = &POLICY["affected"];
    let protocol: Value = serde_json::from_str(SUITE_SCHEMA).expect("suite schema");
    json!([rules["testDirectory"], rules["fixtureDirectory"], POLICY["extensions"],
        protocol["definitions"]["Protocol"]["const"]["importPatterns"], rules["vitestImportPatterns"]]).to_string()
});

pub(super) struct Index {
    path: Option<PathBuf>,
    previous: serde_json::Map<String, Value>,
    next: serde_json::Map<String, Value>,
    changed: bool,
    maximum: usize,
}

impl Index {
    pub(super) fn open(root: &Path, cancelled: &dyn Fn() -> bool) -> Self {
        let path = std::env::current_dir().ok().and_then(|current| cache(root, &current, &TYPECHECK, &|key| std::env::var(key).ok()))
            .and_then(|directory| Some(directory.join(POLICY["affected"]["indexFile"].as_str()?)));
        let maximum = TYPECHECK["limits"]["maximumIndexBytes"].as_u64().expect("index limit") as usize;
        let previous = path.as_ref().and_then(|path| read_bounded(path, maximum, cancelled).ok())
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .filter(|data| data["classification"].as_str() == Some(&CLASSIFICATION))
            .and_then(|mut data| match data["files"].take() { Value::Object(files) => Some(files), _ => None }).unwrap_or_default();
        Self { path, previous, next: Default::default(), changed: false, maximum }
    }

    pub(super) fn row(&mut self, file: &str, facts: &std::fs::Metadata, read: impl FnOnce() -> Option<(Vec<String>, u8)>) -> Option<(Vec<String>, u8)> {
        let millis = match facts.modified().ok()?.duration_since(UNIX_EPOCH) {
            Ok(time) => time.as_secs() as f64 * 1000. + f64::from(time.subsec_nanos()) / 1e6,
            Err(error) => -(error.duration().as_secs_f64() * 1000.),
        };
        let bytes = facts.len();
        if let Some(row) = self.previous.remove(file) {
            if row[0].as_f64() == Some(millis) && row[1].as_u64() == Some(bytes) {
                if let (Some(keys), Some(class @ 0..=2)) = (row[2].as_array().and_then(|keys| keys.iter().map(|key| key.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()), row[3].as_u64()) {
                    self.next.insert(file.to_owned(), row);
                    return Some((keys, class as u8));
                }
            }
        }
        let (keys, class) = read()?;
        self.changed = true;
        self.next.insert(file.to_owned(), json!([millis, bytes, keys, class]));
        Some((keys, class))
    }

    pub(super) fn finish(self, cancelled: &dyn Fn() -> bool) {
        if self.changed || !self.previous.is_empty() {
            if let Some(path) = self.path {
                let mut document = json!({"classification": &*CLASSIFICATION});
                document["files"] = Value::Object(self.next);
                let _ = publish_index(&path, &document, self.maximum, cancelled);
            }
        }
    }
}
