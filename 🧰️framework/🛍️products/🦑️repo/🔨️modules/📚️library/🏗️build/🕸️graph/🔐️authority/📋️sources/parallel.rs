//! 🧵️ Rechecks many stat observations on a few threads, because the passes over the checkout are bound by syscall latency and not by the CPU.

use super::{checkpoint, observation_error, RegistryError};
use RegistryError::{Cancelled, Changed};
use semio_framework_filesystem_workspace::{EntryFacts, Workspace};
use std::sync::atomic::{AtomicBool, Ordering};

const THREADS: usize = 4;
const MINIMUM: usize = 256;

fn verify(workspace: &Workspace, rows: &[(&str, &EntryFacts)], stopped: &dyn Fn() -> bool) -> Result<(), RegistryError> {
    for (path, seen) in rows {
        checkpoint(stopped)?;
        if workspace.entry_facts(path, stopped).map_err(observation_error)?.as_ref() != Some(*seen) { return Err(Changed); }
    }
    Ok(())
}

/// 🔁️ Requires every observed entry to still carry exactly its observed facts; the caller's cancellation is honoured on the calling thread and relayed to the others.
pub(super) fn unchanged(workspace: &Workspace, rows: &[(&str, &EntryFacts)], cancelled: &dyn Fn() -> bool) -> Result<(), RegistryError> {
    if rows.len() < MINIMUM { return verify(workspace, rows, cancelled); }
    let stop = AtomicBool::new(false);
    let chunk = rows.len().div_ceil(THREADS);
    let mut chunks = rows.chunks(chunk);
    let first = chunks.next().unwrap_or_default();
    let mut results = Vec::new();
    std::thread::scope(|scope| {
        let handles: Vec<_> = chunks.map(|part| scope.spawn(|| {
            let result = verify(workspace, part, &|| stop.load(Ordering::Relaxed));
            if result.is_err() { stop.store(true, Ordering::Relaxed); }
            result
        })).collect();
        let result = verify(workspace, first, &|| {
            if cancelled() { stop.store(true, Ordering::Relaxed); }
            stop.load(Ordering::Relaxed)
        });
        if result.is_err() { stop.store(true, Ordering::Relaxed); }
        results.push(result);
        results.extend(handles.into_iter().map(|handle| handle.join().unwrap_or(Err(RegistryError::Unavailable))));
    });
    if cancelled() { return Err(Cancelled); }
    if let Some(error) = results.iter().find_map(|result| result.err().filter(|error| *error != Cancelled)) { return Err(error); }
    if results.iter().any(Result::is_err) { return Err(Cancelled); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(count: usize) -> (std::path::PathBuf, Workspace, Vec<(String, EntryFacts)>) {
        let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = std::fs::canonicalize(parent).unwrap().join(format!("parallel-{}-{count}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for index in 0..count { std::fs::write(root.join(format!("f{index}")), format!("{index}")).unwrap(); }
        let workspace = Workspace::new(&root).unwrap();
        let rows = (0..count).map(|index| { let name = format!("f{index}"); let facts = workspace.entry_facts(&name, &|| false).unwrap().unwrap(); (name, facts) }).collect();
        (root, workspace, rows)
    }

    fn borrowed(rows: &[(String, EntryFacts)]) -> Vec<(&str, &EntryFacts)> { rows.iter().map(|(name, facts)| (name.as_str(), facts)).collect() }

    #[test]
    fn many_unchanged_entries_pass_and_one_changed_entry_among_them_is_found_on_any_thread() {
        let (root, workspace, rows) = fixture(MINIMUM * 3);
        assert_eq!(unchanged(&workspace, &borrowed(&rows), &|| false), Ok(()));
        for target in [0, MINIMUM + 7, rows.len() - 1] {
            std::fs::write(root.join(format!("f{target}")), "changed and longer").unwrap();
            assert_eq!(unchanged(&workspace, &borrowed(&rows), &|| false), Err(Changed), "{target}");
            std::fs::write(root.join(format!("f{target}")), format!("{target}")).unwrap();
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cancellation_stops_every_thread_and_a_short_list_stays_on_the_calling_thread() {
        let (root, workspace, rows) = fixture(MINIMUM * 2);
        let polls = std::sync::atomic::AtomicUsize::new(0);
        let cancelled = || polls.fetch_add(1, Ordering::Relaxed) >= 3;
        assert_eq!(unchanged(&workspace, &borrowed(&rows), &cancelled), Err(Cancelled));
        assert_eq!(unchanged(&workspace, &borrowed(&rows[..8]), &|| false), Ok(()));
        std::fs::remove_dir_all(root).unwrap();
    }
}
