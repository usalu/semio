//! 🔔️ Notifications of the coordinator: contributor tracking from the repository's events, and their delivery to the configured webhook. A notification that cannot be sent becomes a named refusal; the webhook address is a secret and never leaves the transport.

use super::*;
use semio_framework_repo_fleet_http as http;
use std::collections::BTreeMap;
use std::sync::mpsc::{sync_channel, SyncSender};

const TEXTS: &str = include_str!("📖️texts/🔣️.json");
const WAITING: usize = 256;
const CONTENT_LIMIT: usize = 2000;

/// 🚫️ Why a notification was not sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotConfigured,
    UnsupportedAddress,
    Unreachable,
    Insecure,
    Rejected,
    Overloaded,
}

impl Refusal {
    /// 🏷️ The stable name of the refusal.
    pub fn code(self) -> &'static str {
        match self {
            Self::NotConfigured => "notConfigured",
            Self::UnsupportedAddress => "unsupportedAddress",
            Self::Unreachable => "unreachable",
            Self::Insecure => "insecure",
            Self::Rejected => "rejected",
            Self::Overloaded => "overloaded",
        }
    }

    fn warning(self) -> Warning {
        let texts: Value = serde_json::from_str(TEXTS).unwrap_or(Value::Null);
        let text = |language: &str| texts[self.code()][language].as_str().unwrap_or(self.code()).to_string();
        Warning { id: format!("notification:{}", self.code()), kind: "notification".to_string(), severity: "warning".to_string(), message: format!("{} / {}", text("en"), text("de")), created_at: now_rfc3339(), ..Warning::default() }
    }
}

/// 🚚️ Carries one JSON body to an address and answers the status.
pub trait Transport: Send {
    /// 📮️ Posts the body once within a bounded time.
    fn post(&self, address: &str, body: &[u8]) -> Result<u16, Refusal>;
}

/// 📡️ The repository's own HTTP transport with the platform's TLS.
pub struct FleetTransport;

impl Transport for FleetTransport {
    fn post(&self, address: &str, body: &[u8]) -> Result<u16, Refusal> {
        if http::address(address).is_none() {
            return Err(Refusal::UnsupportedAddress);
        }
        let request = http::Request { url: address, headers: &[], deadline: std::time::Instant::now() + Duration::from_secs(10), cancelled: &|| false, maximum_bytes: 1 << 16 };
        match http::post_via(&request, "application/json", body, http::tls::system(), &http::tls::Trust::default()) {
            Ok(response) => Ok(response.status),
            Err(http::Failure::Unavailable(detail)) if detail.starts_with("tls") => Err(Refusal::Insecure),
            Err(_) => Err(Refusal::Unreachable),
        }
    }
}

type Refusals = Arc<Mutex<BTreeMap<&'static str, Warning>>>;

fn refuse(refusals: &Refusals, refusal: Refusal) {
    let mut held = refusals.lock().expect("refusals");
    if !held.contains_key(refusal.code()) {
        let warning = refusal.warning();
        eprintln!("repo coordinator: {}", warning.message);
        held.insert(refusal.code(), warning);
    }
}

/// 📬️ Sends notifications in order on its own thread, so that no request waits for the webhook.
pub struct Notifier {
    queue: Option<SyncSender<Vec<u8>>>,
    refusals: Refusals,
}

impl std::fmt::Debug for Notifier {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Notifier").field("configured", &self.queue.is_some()).finish_non_exhaustive()
    }
}

impl Notifier {
    /// 🆕️ A notifier for one webhook address; an empty address refuses every notification by name.
    pub fn new(address: String, transport: impl Transport + 'static) -> Self {
        let refusals = Refusals::default();
        let queue = (!address.is_empty()).then(|| {
            let (queue, waiting) = sync_channel::<Vec<u8>>(WAITING);
            let refusals = Arc::clone(&refusals);
            std::thread::spawn(move || {
                for body in waiting {
                    match transport.post(&address, &body) {
                        Ok(200..=299) => refusals.lock().expect("refusals").clear(),
                        Ok(_) => refuse(&refusals, Refusal::Rejected),
                        Err(refusal) => refuse(&refusals, refusal),
                    }
                }
            });
            queue
        });
        Self { queue, refusals }
    }

    /// ➕️ Queues one notification.
    pub fn send(&self, title: &str, body: &str) {
        let Some(queue) = &self.queue else { return refuse(&self.refusals, Refusal::NotConfigured) };
        let content: String = format!("{title}\n{body}").chars().take(CONTENT_LIMIT).collect();
        if queue.try_send(to_go_json(&serde_json::json!({ "content": content })).into_bytes()).is_err() {
            refuse(&self.refusals, Refusal::Overloaded);
        }
    }

    /// ⚠️ The refusals since the last delivered notification.
    pub fn refusals(&self) -> Vec<Warning> {
        self.refusals.lock().expect("refusals").values().cloned().collect()
    }
}

/// 🧑️ Who worked on what, as one repository event tells it.
pub fn work_of(kind: &str, payload: &Value) -> Option<(String, &'static str, String)> {
    let text = |key: &str| payload.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    let (family, step) = kind.strip_suffix(".ended")?.split_once('.')?;
    let (item, id) = match (family, step) {
        ("ticket", "open" | "close" | "reopen" | "change") => {
            let part = |key: &str| payload.get(key).and_then(Value::as_i64).unwrap_or_default();
            let id = match text("id") {
                id if id.is_empty() && (part("year"), part("month"), part("day")) != (0, 0, 0) => format!("{}/{:02}/{:02}/{}", part("year"), part("month"), part("day"), text("slug")),
                id => id,
            };
            ("ticket", id)
        }
        ("goal", "open" | "close" | "reopen" | "change") => ("goal", text("id")),
        ("contributor", "add" | "remove") => ("contributor", text("github")),
        ("todo", "create" | "change" | "delete") => ("todo", text("id")),
        _ => return None,
    };
    let author = text("author");
    (!author.is_empty() && !id.is_empty()).then_some((author, item, id))
}

impl Server {
    /// 🛰️ Records who worked on what, releases checkpointed files and announces overlaps.
    pub(super) fn track(&self, kind: &str, payload: &Value) -> Result<(), StoreError> {
        if kind == "checkpoint.ended" {
            let author = payload.get("author").and_then(Value::as_str).ok_or_else(|| StoreError::Corrupt("invalid checkpoint event payload".to_string()))?;
            let listed = |key: &str| payload.get(key).and_then(Value::as_array).map(|items| items.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>()).filter(|items| !items.is_empty());
            return self.repository.record_checkpoint(author, &listed("files_changed").or_else(|| listed("files")).unwrap_or_default());
        }
        let Some((author, item, id)) = work_of(kind, payload) else { return Ok(()) };
        let mut others = self.repository.project_contributors_on_item(item, &id);
        let known = others.contains(&author);
        others.retain(|other| *other != author);
        if !known {
            self.repository.record_contributor_work(&author, item, &id)?;
        }
        self.notifier.send(kind, &to_go_json(payload));
        if !others.is_empty() {
            self.notifier.send("⚠️", &format!("{author} → {item}:{id} ({})", others.join(", ")));
        }
        Ok(())
    }
}
