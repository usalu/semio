//! 🗑️ The last gate before a path leaves the disk, and the plan of the whole workspace cleaning.
//!
//! @see ../🛡️protection/🦀️.rs

use crate::discovery::*;
use crate::local_outputs::{audit_removal, refuse_foreign_removal};
use crate::protection::*;
use crate::tools::Stop;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn delete(path: &Path) -> Result<(), Stop> {
    let outcome = match std::fs::symlink_metadata(path) {
        Ok(state) if state.is_dir() => std::fs::remove_dir_all(path),
        Ok(_) => std::fs::remove_file(path),
        Err(_) => return Ok(()),
    };
    outcome.map_err(|error| Stop::Failed(format!("remove {}: {error}", path.display())))
}

const ACTOR: &str = "workspace-cleanup";

fn ticket_is_held(scan: &Scan<'_>, ticket: &Path) -> bool {
    let named = text(ticket);
    scan.tools.process_commands().is_none_or(|commands| commands.iter().any(|command| command.contains(&named)))
}

fn refusal(scan: &Scan<'_>, path: &Path, prefixes: &[PathBuf], cargo_incremental: bool) -> Option<&'static str> {
    let root = scan.root;
    if intersects_protected(path, &managed_storage_prefixes(root)) || is_native_image_path(path) { return Some("protected"); }
    if !open_ticket_protection(root, path).is_empty() || !open_ticket_generated_output_protection(root, path).is_empty() { return Some("open-ticket"); }
    if cargo_incremental {
        return (!is_rust_incremental_removal_path(root, path, &rust_incremental_search_roots(root)) || rust_incremental_has_working_session(path)).then_some("protected");
    }
    if intersects_protected(path, prefixes) || !removal_protection(root, path, is_inside_ticket_generated_output(root, path)).is_empty() { return Some("protected"); }
    let ticket = ticket_folder_for_path(root, path)?;
    if generated_output_has_live_lease(scan.tools, path, scan.now_ms) { return Some("protected"); }
    ticket_is_held(scan, &ticket).then_some("held")
}

/// 🗑️ Removes one path when every guard allows it and writes the decision to the audit log; `false` means it stays. Nothing inside the folder of a ticket that is not closed is ever removed, and nothing a live process names the ticket for.
pub fn remove_path(scan: &Scan<'_>, path: &Path, dry: bool, prefixes: &[PathBuf], windows_illegal: bool, cargo_incremental: bool) -> Result<bool, Stop> {
    let root = scan.root;
    if refuse_foreign_removal(root, path, ACTOR).is_some() { return Ok(false); }
    if let Some(reason) = refusal(scan, path, prefixes, cargo_incremental) {
        audit_removal(root, ACTOR, path, "refused", reason, dry, "");
        return Ok(false);
    }
    if windows_illegal && !cargo_incremental {
        let local = relative(root, path).map(|part| format!(":(literal){}", text(&part)));
        let indexed = local.and_then(|part| scan.tools.git_paths(root, &["--cached", "--", &part], Duration::from_secs(120), scan.control.cancelled));
        if indexed.is_none_or(|rows| !rows.is_empty()) {
            audit_removal(root, ACTOR, path, "refused", "protected", dry, "");
            return Ok(false);
        }
    }
    if dry {
        audit_removal(root, ACTOR, path, "would-remove", "cleaned", true, "");
        return Ok(true);
    }
    match delete(path) {
        Ok(()) => audit_removal(root, ACTOR, path, "removed", "cleaned", false, ""),
        Err(Stop::Failed(message)) => {
            audit_removal(root, ACTOR, path, "failed", "protected", false, &message);
            return Err(Stop::Failed(message));
        }
        Err(stop) => return Err(stop),
    }
    Ok(true)
}

/// 📋️ What the workspace cleaning removed and what it left because of a protection.
pub struct Report {
    pub removals: Vec<Removal>,
    pub skipped_protected: Vec<String>,
}

fn shown(root: &Path, path: &Path) -> String {
    relative(root, path).map(|local| text(&local)).filter(|local| !local.is_empty()).unwrap_or_else(|| text(path))
}

/// 🧼️ Plans and, unless `dry`, performs the workspace cleaning.
pub fn run_workspace_clean(scan: &Scan<'_>, dry: bool, rust_incremental_max_bytes: u64) -> Result<Report, Stop> {
    let root = scan.root;
    let prefixes = protected_prefixes(root);
    let progress = |phase: &str| (scan.control.progress)(&format!("[clean progress] {phase}"));
    progress("tickets");
    let mut ticket_folders = Vec::new();
    for tickets in discover_ticket_roots(scan)? { ticket_folders.extend(discover_ticket_folders(scan, &tickets)?); }
    let mut skipped: Vec<String> = prefixes.iter().filter(|prefix| prefix.exists()).map(|prefix| shown(root, prefix)).collect();
    let mut pending: Vec<Removal> = Vec::new();
    progress("misplaced");
    pending.extend(collect_misplaced(scan, &prefixes)?);
    pending.extend(collect_root_transient(scan, &prefixes));
    progress("windows-illegal");
    pending.extend(collect_windows_illegal(scan, &prefixes)?);
    progress("gitignore");
    pending.extend(oversized_ignored_removals(scan, &prefixes));
    progress("ticket-generated");
    for folder in &ticket_folders { pending.extend(ticket_generated_output_removals(scan, folder, &prefixes)?); }
    progress("build-artifact");
    pending.extend(build_artifact_removals(scan, &prefixes)?);
    progress("cargo-incremental");
    pending.extend(collect_rust_incremental_removals(scan, rust_incremental_max_bytes)?);
    scan.control.check()?;
    let mut blocked: Vec<PathBuf> = Vec::new();
    let candidates = project_removals(root, pending, &prefixes, &mut |path| blocked.push(path.to_path_buf()));
    skipped.extend(blocked.iter().map(|path| shown(root, path)));
    progress("removal");
    let mut removals = Vec::new();
    for row in candidates {
        scan.control.check()?;
        if remove_path(scan, &resolve(root, Path::new(&row.path)), dry, &prefixes, row.kind == Kind::WindowsIllegal, row.kind == Kind::CargoIncremental)? { removals.push(row); } else { skipped.push(row.path.clone()); }
    }
    Ok(Report { removals, skipped_protected: skipped })
}
