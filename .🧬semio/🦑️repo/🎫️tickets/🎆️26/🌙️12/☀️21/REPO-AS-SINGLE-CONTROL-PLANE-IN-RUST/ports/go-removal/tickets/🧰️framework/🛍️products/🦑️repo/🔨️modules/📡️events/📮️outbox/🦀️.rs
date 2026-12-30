//! 📮️ Outbox: the ticket commands a configured coordinator has not taken yet, one file each, sent in the order they were made.

use super::{post_url, server_addr};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const WAIT: Duration = Duration::from_secs(1);
const BUDGET: Duration = Duration::from_secs(2);
const KEPT: usize = 1000;

/// 🎫️ The coordinator request one lifecycle event stands for, or nothing for an event that is not a ticket command.
pub fn ticket_request(kind: &str, payload: &Value) -> Option<(&'static str, Value)> {
    let (path, action, members): (_, _, &[&str]) = match kind {
        super::TICKET_OPEN_ENDED => ("/ticket/open", "open", &["title", "prompt", "llm", "client", "author", "goal", "parent"]),
        super::TICKET_CLOSE_ENDED => ("/ticket/close", "close", &["summary", "files"]),
        super::TICKET_REOPEN_ENDED => ("/ticket/reopen", "reopen", &["prompt", "llm", "client"]),
        _ => return None,
    };
    let mut body = json!({ "action": action, "ticket_id": payload.get("id")?.as_str()? });
    for member in members {
        if let Some(value) = payload.get(*member).filter(|value| !value.is_null() && value.as_str() != Some("")) {
            body[*member] = value.clone();
        }
    }
    Some((path, body))
}

/// ⚖️ Whether an answer leaves the command in the outbox: the coordinator may take it later.
pub fn is_kept(status: u16) -> bool {
    matches!(status, 401 | 403 | 408 | 429) || status >= 500
}

fn entries(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|value| value == "json")).collect();
    found.sort();
    found
}

/// 🗄️ Sets a refused command aside and says on stderr that the ticket is safe and how the command goes out again.
fn refuse(folder: &Path, entry: &Path, path: &str, status: u16) {
    let refused = folder.join("refused");
    let kept = refused.join(entry.file_name().unwrap_or_default());
    if std::fs::create_dir_all(&refused).and_then(|()| std::fs::rename(entry, &kept)).is_err() {
        return;
    }
    let set_aside = entries(&refused);
    for oldest in set_aside.iter().take(set_aside.len().saturating_sub(KEPT)) {
        let _ = std::fs::remove_file(oldest);
    }
    let (kept, folder) = (kept.display(), folder.display());
    let voice = semio_framework_repo_outcome::Voice::of_process(&std::env::args().collect::<Vec<_>>());
    eprintln!(
        "{}",
        voice.say(
            &format!("repo: the coordinator refused {path} with {status}. The ticket is stored locally; nothing is lost. To send the command again, move {kept} into {folder}; it leaves with the next ticket command."),
            &format!("repo: Der Koordinator hat {path} mit {status} abgelehnt. Das Ticket ist lokal gespeichert; nichts ist verloren. Um den Befehl erneut zu senden, {kept} nach {folder} verschieben; er geht mit dem nächsten Ticket-Befehl hinaus.")
        )
    );
}

/// ➕️ Writes one command into the outbox, dropping the oldest beyond the bound.
pub fn queue(folder: &Path, path: &str, body: &Value) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let waiting = entries(folder);
    for oldest in waiting.iter().take((waiting.len() + 1).saturating_sub(KEPT)) {
        let _ = std::fs::remove_file(oldest);
    }
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let name = format!("{stamp:020}-{}", std::process::id());
    let staged = folder.join(format!("{name}.part"));
    std::fs::write(&staged, json!({ "path": path, "body": body }).to_string())?;
    std::fs::rename(staged, folder.join(format!("{name}.json")))
}

/// 📤️ Sends the waiting commands oldest first and stops at the first one that has to wait; answers how many remain.
pub fn flush(folder: &Path, address: &str) -> usize {
    let started = Instant::now();
    for entry in entries(folder) {
        if started.elapsed() >= BUDGET {
            break;
        }
        let command = std::fs::read(&entry).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let Some((path, body)) = command.as_ref().and_then(|command| Some((command["path"].as_str()?, &command["body"]))) else {
            let _ = std::fs::remove_file(&entry);
            continue;
        };
        match post_url(&format!("{address}{path}"), body.to_string().as_bytes(), WAIT) {
            Ok(status) if !is_kept(status) => {
                if (200..300).contains(&status) {
                    let _ = std::fs::remove_file(&entry);
                } else {
                    refuse(folder, &entry, path, status);
                }
            }
            _ => break,
        }
    }
    entries(folder).len()
}

/// 🚚️ Hands a ticket command to the configured coordinator, now or with a later command. Does nothing without one.
pub fn deliver_ticket(meta_dir: &str, kind: &str, payload: &str) {
    let address = server_addr();
    if address.is_empty() {
        return;
    }
    let Some((path, body)) = serde_json::from_str::<Value>(payload).ok().and_then(|payload| ticket_request(kind, &payload)) else { return };
    let folder = Path::new(meta_dir).join("⚡️cache").join("coordinator-outbox");
    if queue(&folder, path, &body).is_ok() {
        flush(&folder, &address);
    }
}
