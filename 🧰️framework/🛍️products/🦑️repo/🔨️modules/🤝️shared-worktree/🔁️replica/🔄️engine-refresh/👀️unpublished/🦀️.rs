//! 👀️ The self-check of the publish path: the file of every path the replica was asked to publish and did not is compared and the unpublished edit logged.
//! @see ../../📣️unpublished-report/🧬️schema/🔣️.json

use semio_framework_replica_boundary::hash::hash_file;
use semio_framework_replica_engine::{hlc_origin, Replica, Report};
use semio_framework_replica_engine_base::{absolute, mtime_of, wall};
use semio_framework_replica_journal::{event::Operation, hlc::parse_hlc};
use semio_framework_replica_tiers::{unpublished_edit_policy, unpublished_edit_verdict};
use std::{fs, collections::HashSet, io::Write};
use crate::publish::PublishSteps;

pub(crate) trait UnpublishedSteps {
    /// 👀️ Looks at the paths of one publish turn that stayed unpublished (`report.retry`, the apply queue, every path of a turn that scanned nothing because the publish was blocked), forgets the others and logs the file that waited the bound and still differs from the winner, once per digest and `repeatMilliseconds`; a failing log never fails the publish.
    fn watch_unpublished(&mut self, paths: &[String], report: &Report);
}

impl UnpublishedSteps for Replica {
    fn watch_unpublished(&mut self, paths: &[String], report: &Report) {
        let (bound, repeat, limit, max_log, log_path) = unpublished_edit_policy();
        let (now, blocked) = (wall(&self.settings), report.scanned == 0 && !paths.is_empty());
        let retry: HashSet<&str> = report.retry.iter().map(String::as_str).collect();
        for path in paths.iter().take(if blocked { limit } else { paths.len() }) {
            let reason = if retry.contains(path.as_str()) || blocked { "held-back" } else if self.queue.contains(path) { "waiting-apply" } else { "" };
            let meta = if reason.is_empty() || path.starts_with(".git/") || path.starts_with(".cache/") { None } else { fs::symlink_metadata(absolute(&self.settings.worktree, path)).ok().filter(|meta| meta.is_file()) };
            let Some(meta) = meta else { self.unpublished.waiting.remove(path); continue };
            if blocked && self.unchanged(path, &meta) { self.unpublished.waiting.remove(path); continue; }
            let mtime = mtime_of(&meta) as u64;
            let first = match self.unpublished.waiting.get(path) { Some((first, stamp)) if *stamp == mtime => *first, _ => now };
            if !self.unpublished.waiting.contains_key(path) && self.unpublished.waiting.len() >= limit { continue; }
            self.unpublished.waiting.insert(path.clone(), (first, mtime));
            if now.saturating_sub(first) < bound { continue; }
            let Ok(hashed) = hash_file(&absolute(&self.settings.worktree, path)) else { continue };
            let (winner, winner_ms, winner_hlc) = match self.manifest.get(path) {
                Some(entry) => (match &entry.operation { Operation::Put { sha256, .. } => Some(sha256.clone()), _ => None }, parse_hlc(&entry.hlc).ok().map(|parsed| parsed.ms), Some(entry.hlc.clone())),
                None => (None, None, None),
            };
            match unpublished_edit_verdict(&hashed.sha256, winner.as_deref(), winner_ms, mtime, Some(first), now, bound) {
                "none" => { self.unpublished.waiting.remove(path); }
                "report" => {
                    if self.unpublished.logged.get(path).is_some_and(|(sha, at)| *sha == hashed.sha256 && now.saturating_sub(*at) < repeat) { continue; }
                    self.unpublished.logged.insert(path.clone(), (hashed.sha256.clone(), now));
                    let line = serde_json::json!({"version": 1, "path": path, "reason": reason, "local": {"sha256": hashed.sha256, "mtimeMs": mtime}, "winner": winner_hlc.as_ref().map(|hlc| serde_json::json!({"sha256": winner, "origin": hlc_origin(hlc), "hlc": hlc})), "sinceMs": first, "atMs": now});
                    let log = absolute(&self.settings.worktree, &log_path);
                    let _ = (|| -> std::io::Result<()> {
                        if let Some(parent) = log.parent() { fs::create_dir_all(parent)?; }
                        if fs::metadata(&log).is_ok_and(|meta| meta.len() > max_log) { fs::rename(&log, log.with_extension("jsonl.old"))?; }
                        writeln!(fs::OpenOptions::new().create(true).append(true).open(&log)?, "{line}")
                    })();
                }
                _ => {}
            }
        }
        if self.unpublished.logged.len() > limit { self.unpublished.logged.clear(); }
    }
}
