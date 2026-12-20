//! 🧵️ The module hold of a replica engine: a bounded warm-up of the importer index from the published modules, and the verdicts that hold back the delete or the change of a module while another module still imports what it loses.
//! @see ../🧵️module-hold/🦀️.rs

use semio_framework_replica_apply::module_hold;
use semio_framework_replica_engine_base::{absolute, mtime_of, wall, Known, Settings};
use semio_framework_replica_journal::event::Operation;
use std::{collections::{BTreeMap, HashMap}, fs};

/// 🧵️ Reads one bounded slice of the published modules into the importer index of the module hold, resuming where the last turn stopped and starting again after the last row.
pub fn warm(settings: &Settings, files: &BTreeMap<String, Known>, hold: &mut module_hold::Hold, cursor: &mut Option<String>, stamps: &mut HashMap<String, (u64, u64)>) {
    let policy = module_hold::Policy::standard();
    let range = match &*cursor { Some(path) => files.range::<String, _>((std::ops::Bound::Excluded(path), std::ops::Bound::Unbounded)), None => files.range::<String, _>(..) };
    let (mut visited, mut last, mut rows, mut broke) = (0usize, None, Vec::new(), false);
    for (path, known) in range {
        visited += 1;
        last = Some(path.clone());
        if let Operation::Put { bytes, .. } = &known.entry.operation {
            if policy.eligible(path, *bytes) && stamps.get(path) != Some(&(known.mtime_ms as u64, *bytes)) { rows.push((path.clone(), *bytes, known.mtime_ms)); }
        }
        if visited >= policy.warm_visits || rows.len() >= policy.warm_files { broke = true; break; }
    }
    *cursor = if broke { last } else { None };
    for (path, bytes, mtime_ms) in rows {
        let target = absolute(&settings.worktree, &path);
        let Ok(text) = fs::read_to_string(&target) else { continue };
        let facts = module_hold::parse(&text);
        hold.index.observe(&path, &facts);
        if fs::metadata(&target).is_ok_and(|meta| mtime_of(&meta) == mtime_ms) { hold.index.commit(&path, &facts); }
        stamps.insert(path, (mtime_ms as u64, bytes));
    }
}

/// 🗑️ Tells whether the delete of a module is held back this turn: a module that still exists on disk imports it and the hold bound has not passed; the importers that may have been fixed a moment ago are read again first.
pub fn delete_blocks(settings: &Settings, hold: &mut module_hold::Hold, path: &str) -> bool {
    if !module_hold::Policy::standard().eligible(path, 0) { return false; }
    let now = wall(settings);
    let exists = |candidate: &str| fs::symlink_metadata(absolute(&settings.worktree, candidate)).is_ok();
    let mut previous: Option<module_hold::Verdict> = None;
    for _ in 0..8 {
        let decision = hold.decide_delete(path, &exists, now);
        if decision.action != "hold" { return false; }
        let Some(importer) = decision.verdict.importer.clone() else { return true };
        if previous.as_ref() == Some(&decision.verdict) { return true; }
        previous = Some(decision.verdict);
        if let Ok(text) = fs::read_to_string(absolute(&settings.worktree, &importer)) { hold.index.observe(&importer, &module_hold::parse(&text)); } else { return true; }
    }
    true
}

/// 🧵️ Tells whether a changed module is held back this turn: it lost an export another module still imports, or imports a relative target that does not exist, and the hold bound has not passed.
pub fn blocks(settings: &Settings, hold: &mut module_hold::Hold, path: &str, bytes: u64) -> bool {
    let policy = module_hold::Policy::standard();
    let (is_module, checked) = (policy.eligible(path, bytes), module_hold::syntax_eligible(policy, path, bytes));
    if !is_module && !checked { return false; }
    let Ok(text) = fs::read_to_string(absolute(&settings.worktree, path)) else { return false };
    let now = wall(settings);
    let error = if checked { module_hold::syntax_error(policy, path, &text) } else { None };
    if error.is_some() || !is_module { return hold.decide_syntax(path, error.as_deref(), now).action == "hold"; }
    let facts = module_hold::parse(&text);
    let exists = |candidate: &str| fs::symlink_metadata(absolute(&settings.worktree, candidate)).is_ok();
    let mut previous: Option<module_hold::Verdict> = None;
    for _ in 0..8 {
        let decision = hold.decide(path, &facts, &exists, now);
        if decision.action != "hold" { return false; }
        let Some(importer) = decision.verdict.importer.clone().filter(|_| decision.verdict.reason == "lost-export") else { return true };
        if previous.as_ref() == Some(&decision.verdict) { return true; }
        previous = Some(decision.verdict);
        if let Ok(text) = fs::read_to_string(absolute(&settings.worktree, &importer)) { hold.index.observe(&importer, &module_hold::parse(&text)); } else { return true; }
    }
    true
}
