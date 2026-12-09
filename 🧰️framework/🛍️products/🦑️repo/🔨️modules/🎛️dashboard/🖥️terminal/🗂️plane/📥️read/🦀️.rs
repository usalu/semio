//! 📥️ What the control-plane views read, entirely in process: the ticket index and goal forest of the repo domain, the claim
//! journals folded by the shared claim fold, and the agent-session registry of this checkout. Every read is plain data a view
//! turns into rows, so a snapshot renders the same text on every terminal; the folder watch tells a view when to read again.
//!
//! @see 🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🦀️.rs
//! @see 🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🦀️.rs

use dashboard_repo_domain::{goal_forest_of, goal_index, ticket_index_while, GoalRow, TicketEntry};
use semio_framework_agent_sessions as sessions;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use semio_framework_filesystem_file_claims as file_claims;
use semio_framework_filesystem_folder_watch::{Accept, Subject, Watch};

/// 🧭️ The sources a view can read, each refreshed on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Domain { Work, Claims, Agents }

impl Domain {
    pub const ALL: [Domain; 3] = [Domain::Work, Domain::Claims, Domain::Agents];
    pub fn bit(self) -> u8 { 1 << self as u8 }
}

/// 🕰️ The wall clock in milliseconds since the Unix epoch.
pub fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|elapsed| elapsed.as_millis() as u64).unwrap_or_default() }

// #region 🔖️Work
/// 🎫️ Every ticket and the goal forest they hang under, read together because both come from one pass over the ticket folders.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub tickets: Vec<TicketEntry>,
    pub goals: Vec<GoalRow>,
    pub at_ms: u64,
}

/// 🎫️ Reads the tickets and goals, abandoning at the next ticket boundary once `cancel` is raised.
pub fn read_work(root: &Path, cancel: &AtomicBool) -> Option<Work> {
    let tickets = ticket_index_while(root, || !cancel.load(Ordering::Acquire))?;
    let goals = goal_forest_of(&goal_index(root), &tickets);
    Some(Work { tickets, goals, at_ms: now_ms() })
}

/// 📂️ The files directly inside a ticket folder, repository-relative names in path order.
pub fn ticket_folder_files(folder: &str) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder).into_iter().flatten().filter_map(Result::ok).map(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) { format!("{name}/") } else { name }
    }).collect();
    names.sort();
    names
}
// #endregion 🔖️Work

// #region 🔖️Claims
/// 🏷️ One live claim: who holds which path since when, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimRow {
    pub path: String,
    pub agent: String,
    pub since_ms: u64,
    pub at_ms: u64,
    pub ticket: Option<String>,
    pub note: Option<String>,
}

/// ⚠️ A claim that was refused because another agent already held an overlapping path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub path: String,
    pub agent: String,
    pub held_by: String,
    pub held_path: String,
    pub at_ms: u64,
}

/// 🏷️ The folded claim journals at one instant; `skipped` names why the shared store was not read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Claims {
    pub rows: Vec<ClaimRow>,
    pub conflicts: Vec<Conflict>,
    pub skipped: Option<String>,
    pub at_ms: u64,
}

fn environment(name: &str) -> Option<String> { std::env::var(name).ok() }

/// 🏷️ Folds the shared claim journals the way `repo claim list` does, without starting a process.
pub fn read_claims(root: &Path) -> Result<Claims, String> {
    let directories = file_claims::Directories::resolve(root, &environment);
    let skipped = directories.skipped.as_ref().and_then(|skipped| skipped["access"].as_str()).map(str::to_owned);
    let events = directories.read().map_err(|_| "claim journals are unreadable".to_string())?;
    let at_ms = now_ms();
    let state = file_claims::fold(&events, at_ms);
    let rows = state.claims.iter().map(|claim| {
        let latest = events.iter().filter(|event| event.kind == "claimed" && event.agent == claim.agent && event.path == claim.path).max_by_key(|event| event.at);
        ClaimRow { path: claim.path.into(), agent: claim.agent.into(), since_ms: claim.since, at_ms: claim.at, ticket: latest.and_then(|event| event.ticket.clone()), note: latest.and_then(|event| event.note.clone()) }
    }).collect();
    let text = |value: &serde_json::Value, key: &str| value[key].as_str().unwrap_or_default().to_string();
    let conflicts = state.conflicts.iter().map(|value| Conflict { path: text(value, "path"), agent: text(value, "agent"), held_by: text(value, "heldBy"), held_path: text(value, "heldPath"), at_ms: value["atMs"].as_u64().unwrap_or_default() }).collect();
    Ok(Claims { rows, conflicts, skipped, at_ms })
}

/// 🌐️ The reason a shared store was skipped, in the language asked for.
pub fn skipped_text(access: &str, language: &str) -> String { semio_framework_store_gate::skip_text(access, language).unwrap_or(access).to_string() }
// #endregion 🔖️Claims

// #region 🔖️Agents
/// 🪪️ One agent session of this checkout as the registry publishes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentRow {
    pub session: String,
    pub agent: String,
    pub client: String,
    pub state: String,
    pub last_seen_ms: u64,
    pub opened_ms: u64,
    pub share_basis_points: u64,
    pub at_ms: u64,
    pub scopes: Vec<String>,
}

/// 🪪️ The agent sessions of the checkout at `root`, as `repo session list` reads them.
pub fn read_agents(root: &Path) -> Vec<AgentRow> {
    let registry = sessions::registry(&environment);
    let at_ms = now_ms();
    sessions::list(&registry, &sessions::worktree(root), at_ms, sessions::alive).iter().map(|row| {
        let session = &row["session"];
        AgentRow {
            session: sessions::text(&session["id"]).into(), agent: sessions::text(&session["agent"]["id"]).into(), client: sessions::text(&session["agent"]["client"]).into(),
            state: sessions::text(&row["state"]).into(), last_seen_ms: sessions::number(&row["lastSeenMs"]), opened_ms: sessions::number(&session["openedAtMs"]),
            share_basis_points: sessions::number(&row["shareBasisPoints"]), at_ms,
            scopes: sessions::rows(&session["capability"]["scopes"]).iter().map(|scope| sessions::text(scope).to_string()).collect(),
        }
    }).collect()
}
// #endregion 🔖️Agents

// #region 🔖️Watch
/// 📂️ The folders whose changes make `domain` stale, each with the levels below it that hold documents.
pub fn subjects(domain: Domain, root: &Path) -> Vec<Subject> {
    let meta = root.join(".🧬semio/🦑️repo");
    match domain {
        Domain::Work => vec![Subject { path: meta.join("🎫️tickets"), depth: 4 }, Subject { path: meta.join("🎯️goals"), depth: 6 }],
        Domain::Claims => file_claims::Directories::resolve(root, &environment).watched().into_iter().map(|(path, depth)| Subject { path, depth }).collect(),
        Domain::Agents => vec![Subject { path: sessions::registry(&environment).join(sessions::worktree(root)), depth: 0 }],
    }
}

/// 🎯️ Which changed paths make `domain` stale: ticket and goal documents, claim journal files, session records. Heartbeat files of live sessions are no records, so an idle agent does not wake the views.
pub fn accepts(domain: Domain) -> Accept {
    fn name(path: &Path) -> &str { path.file_name().and_then(|name| name.to_str()).unwrap_or_default() }
    match domain {
        Domain::Work => Arc::new(|path| matches!(name(path), "🎫️ticket.json" | "🎯️goal.json")),
        Domain::Claims => Arc::new(file_claims::is_journal_file),
        Domain::Agents => Arc::new(|path| path.extension().is_some_and(|extension| extension == "json")),
    }
}

/// 👀️ Subscribes to the sources of `domain`: the operating system reports, the fingerprint compares where it cannot.
pub fn watch(domain: Domain, root: &Path, notify: impl Fn() + Send + 'static) -> Watch { Watch::start(subjects(domain, root), accepts(domain), notify) }
// #endregion 🔖️Watch

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn the_work_domain_accepts_only_ticket_and_goal_documents() {
        let accept = accepts(Domain::Work);
        assert!(accept(Path::new("a/🎫️ticket.json")) && accept(Path::new("a/🎯️goal.json")));
        assert!(!accept(Path::new("a/notes.md")) && !accept(Path::new("a/🗑️generated/out.json")));
        assert!(accepts(Domain::Agents)(Path::new("s/one.json")) && !accepts(Domain::Agents)(Path::new("s/one.heartbeat")));
        assert!(accepts(Domain::Claims)(Path::new("c/0001-a-1.json")) && !accepts(Domain::Claims)(Path::new("c/.0001.json.1.tmp")));
    }

    #[test]
    fn a_new_ticket_document_wakes_the_work_subscription() {
        let root = std::env::temp_dir().join(format!("plane-watch-{}", std::process::id()));
        let tickets = root.join(".🧬semio/🦑️repo/🎫️tickets");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&tickets).unwrap();
        std::fs::create_dir_all(root.join(".🧬semio/🦑️repo/🎯️goals")).unwrap();
        let (sender, receiver) = mpsc::channel();
        let watch = watch(Domain::Work, &root, move || { let _ = sender.send(()); });
        std::thread::sleep(Duration::from_millis(400));
        while receiver.try_recv().is_ok() {}
        let folder = tickets.join("🎆️26/🌙️12/☀️06/ADD-VIEW");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("🎫️ticket.json"), "{}").unwrap();
        assert!(receiver.recv_timeout(Duration::from_secs(5)).is_ok());
        drop(watch);
        let _ = std::fs::remove_dir_all(&root);
    }
}
