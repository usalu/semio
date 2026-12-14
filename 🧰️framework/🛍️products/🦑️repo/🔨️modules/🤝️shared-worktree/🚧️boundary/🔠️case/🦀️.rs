//! 🔠️ The case-only renames and the spelling rank of the shared worktree: the plan that makes the disk spell a path as given, the finding for a refused clash, and the rank of composed over decomposed spellings.
//! @see ../🔤️fold/🦀️.rs

use serde_json::Value;
use std::{fs, io, path::Path};

const CASE_TEXTS: &str = include_str!("../../🔁️replica/🔠️case-guard/📖️texts/🔣️.json");

/// 🔠️ The case-insensitive key of a path: the checked-in fold of the boundary (NFC, the Unicode case-fold table, NFC again); twin of `foldPathV1`.
pub fn fold_path(path: &str) -> String { crate::fold::fold_name(path) }

/// 🥇️ Tells whether the entry `path` at `hlc` ranks above the clashing entry `other` at `other_hlc`: a composed (NFC) spelling always ranks above a decomposed one, otherwise the newer hlc ranks higher; twin of `outranksV1`.
pub fn spelling_outranks(path: &str, hlc: &str, other: &str, other_hlc: &str) -> bool {
    use crate::normalize::nfc;
    let composed = nfc(path) == path;
    if composed != (nfc(other) == other) { composed } else { hlc > other_hlc }
}

/// 🔠️ The finding for a refused put of `path` beside its live `twin`, in English and German; twin of `caseCollisionFindingV1`.
pub fn case_collision_finding(path: &str, twin: &str) -> (String, String) {
    let texts: Value = serde_json::from_str(CASE_TEXTS).unwrap_or(Value::Null);
    let message = &texts["messages"]["finding.case-collision"];
    let fill = |language: &str| message[language].as_str().unwrap_or_default().replace("{path}", path).replace("{twin}", twin);
    (fill("en"), fill("de"))
}

/// 🔠️ One rename of a case-only plan: in `directory` (relative, empty for the root) the entry `from` becomes `to`; twin of `CaseRenameStepV1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseRenameStep { pub directory: String, pub from: String, pub to: String }

/// 🔠️ The renames that make the disk spell `target` exactly as given: a component listed under another spelling of its fold is renamed (a directory takes its subtree along), one listed exactly is kept, one nothing lists ends the walk; twin of `caseRenamePlanV1`, the same vectors.
pub fn case_rename_plan(target: &str, listing: &dyn Fn(&str) -> Vec<String>) -> Vec<CaseRenameStep> {
    let (mut steps, mut directory, mut held) = (Vec::new(), String::new(), String::new());
    let below = |base: &str, name: &str| if base.is_empty() { name.to_owned() } else { format!("{base}/{name}") };
    for component in target.split('/') {
        let names = listing(&held);
        let mut name = component.to_owned();
        if !names.iter().any(|item| item == component) {
            let key = fold_path(component);
            let Some(found) = names.iter().find(|item| fold_path(item) == key) else { break };
            steps.push(CaseRenameStep { directory: directory.clone(), from: found.clone(), to: component.to_owned() });
            name = found.clone();
        }
        directory = below(&directory, component);
        held = below(&held, &name);
    }
    steps
}

/// 🔠️ Renames what the disk holds under another spelling of `target` to its spelling, every step through a temporary name in the same directory; returns the steps done; twin of `renameCaseV1`.
pub fn rename_case(root: &Path, target: &str) -> io::Result<Vec<CaseRenameStep>> {
    let at = |directory: &str| directory.split('/').filter(|part| !part.is_empty()).fold(root.to_path_buf(), |path, part| path.join(part));
    let plan = case_rename_plan(target, &|directory| fs::read_dir(at(directory)).map(|entries| entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect()).unwrap_or_default());
    for step in &plan {
        let parent = at(&step.directory);
        let temporary = parent.join(format!(".{}-{}.case-rename", std::process::id(), step.from.len()));
        fs::rename(parent.join(&step.from), &temporary)?;
        fs::rename(&temporary, parent.join(&step.to))?;
    }
    Ok(plan)
}
