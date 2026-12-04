//! 🧯️ Recognizes explicit Bun test cohorts for the registered guarded executor.
use semio_framework_filesystem_workspace::Workspace;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const OPERANDS: &str = "🧰️framework/🔨️modules/🏃️process/🧪️testing/🟨️bun/🚧️operands/🧬️schema/🔣️.json";
const SOURCE: &[u8] = include_bytes!("../🚧️operands/🧬️schema/🔣️.json");
const GUARD: &str = "🧰️framework/🔨️modules/🏃️process/🧪️testing/🟨️bun/🧯️ceiling/📜️script.ts";
const GUARD_SOURCE: &[u8] = include_bytes!("📜️script.ts");
static PROTOCOL: LazyLock<Value> = LazyLock::new(|| serde_json::from_slice::<Value>(SOURCE)
    .expect("authored Bun test operand policy")["definitions"]["Protocol"]["const"].clone());

fn has(list: &str, flag: &str) -> bool {
    PROTOCOL[list].as_array().expect("Bun operand flags").iter().any(|entry| entry == flag)
}

fn explicit(path: &str) -> bool {
    path.starts_with("./") || path.starts_with("../")
        || cfg!(windows) && (path.starts_with(".\\") || path.starts_with("..\\"))
}

/// 🎯️ Requires every operand to be an explicit, existing file inside the selected checkout.
fn exact_operands(root: &Path, cwd: &Path, args: &[String]) -> bool {
    let (Some(root), Some(cwd)) = (root.canonicalize().ok(), cwd.canonicalize().ok()) else { return false; };
    if !cwd.starts_with(&root) { return false; }
    let mut operands = 0;
    let maximum = PROTOCOL["maximumDirectOperands"].as_u64().expect("Bun operand bound");
    let mut arguments = args.iter().map(String::as_str);
    while let Some(argument) = arguments.next() {
        if argument.starts_with('-') {
            let (flag, inline) = argument.split_once('=').map_or((argument, None), |(key, value)| (key, Some(value)));
            if has("directValueFlags", flag) {
                if inline.or_else(|| arguments.next()).is_none_or(|value| value.is_empty() || value.starts_with('-')) { return false; }
            } else if inline.is_some() || !has("directSwitches", flag) { return false; }
        } else {
            operands += 1;
            if operands > maximum || !explicit(argument) { return false; }
            let path = cwd.join(argument);
            if !path.symlink_metadata().is_ok_and(|facts| facts.is_file())
                || !path.canonicalize().is_ok_and(|path| path.starts_with(&root)) { return false; }
        }
    }
    operands != 0
}

fn matches(workspace: &Workspace, path: &str, expected: &[u8]) -> Option<()> {
    let mut bytes = Vec::new();
    workspace.observe_bytes(path, expected.len() as u64, &|| false, &mut |part| bytes.extend_from_slice(part)).ok()?;
    (bytes == expected).then_some(())
}

/// 🧷️ Selects the authored guard for an exact cohort and the same operand policy on disk.
pub fn guarded_entry(root: &Path, cwd: &Path, args: &[String]) -> Option<PathBuf> {
    if !exact_operands(root, cwd, args) { return None; }
    let root = root.canonicalize().ok()?;
    let workspace = Workspace::new(&root).ok()?;
    matches(&workspace, GUARD, GUARD_SOURCE)?;
    matches(&workspace, OPERANDS, SOURCE)?;
    Some(root.join(GUARD))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(PathBuf);
    impl Drop for Scratch { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    #[test]
    fn changed_and_truncated_guard_inputs_are_refused() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("guard-bytes-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let _scratch = Scratch(root.clone());
        let workspace = Workspace::new(&root).unwrap();
        let file = root.join("authority");
        let original = b"guard source";
        std::fs::write(&file, original).unwrap();
        assert!(matches(&workspace, "authority", original).is_some());
        std::fs::write(&file, b"other source").unwrap();
        assert!(matches(&workspace, "authority", original).is_none());
        std::fs::write(&file, b"guard").unwrap();
        assert!(matches(&workspace, "authority", original).is_none());
    }

    #[test]
    fn direct_operands_match_closed_vectors() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = output.join(format!("bun-args-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let _scratch = Scratch(root.clone());
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/🔣️routes.json")).unwrap();
        for (index, case) in cases.as_array().unwrap().iter().enumerate() {
            let workspace = root.join(index.to_string());
            std::fs::create_dir(&workspace).unwrap();
            if let Some(files) = case["files"].as_array() {
                for file in files { std::fs::write(workspace.join(file.as_str().unwrap()), "").unwrap(); }
            }
            let args = serde_json::from_value::<Vec<String>>(case["arguments"].clone()).unwrap();
            assert_eq!(exact_operands(&workspace, &workspace, &args[1..]), case["direct"] == true, "{case}");
        }
    }
}
