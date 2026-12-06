//! 🧶 Selects the lockfiles affected by sealed live and overlay Cargo inputs.

use std::collections::{BTreeMap, BTreeSet};

pub type WorkspaceInputs = BTreeMap<String, BTreeSet<String>>;

#[derive(Debug, PartialEq, Eq)]
pub struct LockPlan {
    pub regenerate: Vec<String>,
    pub remove: Vec<String>,
    pub total: usize,
}

/// 🗺️ Determines which workspaces need lock regeneration or removal.
pub fn lock_plan(
    overlay: &WorkspaceInputs,
    live: &WorkspaceInputs,
    changed: &[String],
    deleted: &[String],
    exists: impl Fn(&str) -> bool,
) -> LockPlan {
    let touched = |inputs: &BTreeSet<String>, paths: &[String]| paths.iter().any(|path| inputs.contains(path));
    let mut regenerate: BTreeSet<&str> = overlay.iter().filter(|(_, inputs)| touched(inputs, changed))
        .map(|(root, _)| root.as_str()).collect();
    let mut remove = Vec::new();
    for (root, _) in live.iter().filter(|(_, inputs)| touched(inputs, deleted)) {
        if overlay.contains_key(root) {
            regenerate.insert(root);
        } else {
            let manifest = if root == "." { "Cargo.toml".to_owned() } else { format!("{root}/Cargo.toml") };
            if !exists(&manifest) { remove.push(root.as_str()); }
        }
    }
    let total = overlay.keys().chain(live.keys()).collect::<BTreeSet<_>>().len();
    let sorted = |mut roots: Vec<&str>| {
        roots.sort_unstable_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
        roots.into_iter().map(str::to_owned).collect()
    };
    LockPlan { regenerate: sorted(regenerate.into_iter().collect()), remove: sorted(remove), total }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn stage_plan_matches_shared_cases() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/plan.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let inputs = |key: &str| serde_json::from_value::<WorkspaceInputs>(case[key].clone()).unwrap();
            let paths = |key: &str| serde_json::from_value::<Vec<String>>(case[key].clone()).unwrap();
            let existing = paths("existing").into_iter().collect::<BTreeSet<_>>();
            let plan = lock_plan(&inputs("overlay"), &inputs("live"), &paths("changed"), &paths("deleted"), |path| existing.contains(path));
            assert_eq!(json!({"regenerate":plan.regenerate,"remove":plan.remove,"total":plan.total}), case["plan"], "{}", case["name"]);
        }
    }
}
