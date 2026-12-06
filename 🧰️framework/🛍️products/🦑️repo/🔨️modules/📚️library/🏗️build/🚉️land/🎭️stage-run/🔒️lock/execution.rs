//! 🧪 Runs and verifies the whole Cargo lock cohort before it can modify a stage.

use super::plan::LockPlan;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation { Update, Verify }

impl Operation {
    /// 📜 Selects the offline Cargo arguments for a single workspace.
    pub fn arguments(self, manifest: &str) -> Vec<&str> {
        match self {
            Self::Update => vec!["update", "--workspace", "--offline", "--manifest-path", manifest],
            Self::Verify => vec!["metadata", "--locked", "--offline", "--manifest-path", manifest, "--format-version=1"],
        }
    }
}

pub struct ChildResult { pub status: Option<i32>, pub output: String }

#[derive(Debug)]
pub enum Error {
    Cancelled,
    Child { operation: Operation, manifest: String, status: Option<i32>, output: String },
    ReadLock { path: String, detail: String },
}

#[derive(Debug)]
pub struct ReadyLocks {
    pub writes: Vec<(String, Vec<u8>)>,
    pub deletes: Vec<String>,
}

fn member(root: &str, name: &str) -> String {
    if root == "." { name.to_owned() } else { format!("{root}/{name}") }
}

/// 🗝 Returns the verified bytes. The caller retains the stage and overlay owners until commit.
pub fn execute(
    plan: &LockPlan,
    cancelled: &dyn Fn() -> bool,
    mut child: impl FnMut(Operation, usize, &str, &[&str]) -> ChildResult,
    mut read_lock: impl FnMut(&str) -> Result<Vec<u8>, String>,
    native_check: impl Fn(&str, &[u8]) -> Option<Result<(), String>>,
) -> Result<ReadyLocks, Error> {
    let check = || if cancelled() { Err(Error::Cancelled) } else { Ok(()) };
    let mut cargo = |operation: Operation, index, root: &str| {
        check()?;
        let manifest = member(root, "Cargo.toml");
        let result = child(operation, index, root, &operation.arguments(&manifest));
        check()?;
        if result.status != Some(0) {
            return Err(Error::Child { operation, manifest, status: result.status, output: result.output });
        }
        Ok(())
    };
    for (index, root) in plan.regenerate.iter().enumerate() {
        cargo(Operation::Update, index, root)?;
    }
    let mut writes = Vec::new();
    for (index, root) in plan.regenerate.iter().enumerate() {
        check()?;
        let path = member(root, "Cargo.lock");
        let mut read = || read_lock(&path).map_err(|detail| Error::ReadLock { path: path.clone(), detail });
        let bytes = read()?;
        match native_check(root, &bytes) {
            Some(result) => result.map_err(|detail| Error::ReadLock { path: path.clone(), detail })?,
            None => {
                cargo(Operation::Verify, index, root)?;
                if read()? != bytes { return Err(Error::ReadLock { path, detail: "Cargo.lock changed during verification".into() }); }
            }
        }
        writes.push((path, bytes));
    }
    check()?;
    let deletes = plan.remove.iter().map(|root| member(root, "Cargo.lock")).collect();
    Ok(ReadyLocks { writes, deletes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::cell::Cell;

    #[test]
    fn stage_execution_matches_shared_cases() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/execution.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let plan = LockPlan {
                regenerate: serde_json::from_value(case["regenerate"].clone()).unwrap(),
                remove: serde_json::from_value(case["remove"].clone()).unwrap(),
                total: 0,
            };
            let cancelled = Cell::new(false);
            let mut observed = Vec::new();
            let mut reads = 0;
            let result = execute(&plan, &|| cancelled.get(), |operation, index, _, argv| {
                let name = match operation { Operation::Update => "update", Operation::Verify => "verify" };
                observed.push(format!("{name}:{}", argv[4]));
                let stop = case["stop"].as_str().unwrap();
                if stop == "cancel" { cancelled.set(true); }
                let status = if cancelled.get() || (index == 1 && stop == name) { Some(101) } else { Some(0) };
                ChildResult { status, output: String::new() }
            }, |_| { reads += 1; Ok(vec![1]) }, |_, _| None);
            let name = match result {
                Ok(locks) => {
                    assert_eq!(locks.writes.len(), plan.regenerate.len());
                    assert_eq!(locks.deletes.len(), plan.remove.len());
                    assert_eq!(reads, plan.regenerate.len() * 2);
                    "ready"
                }
                Err(Error::Child { operation: Operation::Update, .. }) => "update",
                Err(Error::Child { operation: Operation::Verify, .. }) => "verify",
                Err(Error::Cancelled) => "cancelled",
                Err(error) => panic!("{error:?}"),
            };
            if matches!(name, "update" | "cancelled") { assert_eq!(reads, 0); }
            assert_eq!(case["outcome"], name);
            assert_eq!(serde_json::to_value(observed).unwrap(), case["calls"]);
        }
    }
}
