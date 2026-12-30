//! 🧾️ `repo remote-cache evidence [list]`: the evidence a running cache server keeps of the writes it refused, asked with the shared remote-cache client. `show` stays with the TypeScript command, which can unpack Brotli.
//!
//! @see ../⌨️command/🟦️.ts `remoteCacheEvidenceV1`
use semio_framework_pack_json::{self as json, JsonMemberPolicy, Value};
use semio_framework_repo_remote_cache_client::{self as client, both, text, LANGUAGES};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const MAXIMUM_BYTES: usize = 16 * 1024 * 1024;

fn parse(bytes: &[u8]) -> Option<Value> { json::parse_bytes(bytes, JsonMemberPolicy::Reject).ok() }

/// 🧭️ A request for the evidence list and the language its notices were asked in.
#[derive(Debug, PartialEq)]
pub struct Request { pub language: Option<String> }

impl Request {
    /// 🔤️ Reads the words left after `remote-cache evidence`; `None` for everything this command does not answer (`show`, an unknown or repeated option, an unknown language).
    pub fn parse(words: &[String]) -> Option<Self> {
        let (mut language, mut listed) = (None, false);
        let mut words = words.iter().map(String::as_str);
        while let Some(word) = words.next() {
            match word.split_once('=').map_or((word, None), |(name, value)| (name, Some(value))) {
                ("--language", value) if language.is_none() => language = Some(value.or_else(|| words.next()).filter(|value| LANGUAGES.contains(value))?.to_owned()),
                ("list", None) if !listed => listed = true,
                _ => return None,
            }
        }
        Some(Self { language })
    }
}

/// ⏳️ The progress notice, in the asked language or in every language.
pub fn progress(language: Option<&str>) -> String {
    LANGUAGES.iter().filter(|id| language.is_none_or(|asked| asked == **id)).map(|id| text(id, "evidence.progress", &[])).collect::<Vec<_>>().join("\n")
}

/// 📋️ The printed `EvidenceList` of a server answer; `None` when it is not a closed list.
pub fn render(body: &[u8]) -> Option<String> {
    let mut document = json::Object::new();
    document.insert("version".to_owned(), 1u64.into());
    document.insert("action".to_owned(), "list".into());
    document.insert("evidence".to_owned(), parse(body)?.as_object()?.get("evidence")?.clone());
    let document = Value::Object(document);
    client::is("EvidenceList", &document).then(|| json::to_string_pretty(&document) + "\n")
}

/// 🏁️ How a request ended: with its document, with the reason there is none, or by the caller's cancellation.
#[derive(Debug, PartialEq)]
pub enum Outcome { Document(String), Failed(String), Cancelled }

fn fetch(root: PathBuf, environment: Arc<BTreeMap<String, String>>, cancelled: Arc<AtomicBool>) -> Result<String, String> {
    let answer = client::ask(&root, &environment, &cancelled, |resolution| {
        let response = resolution.get(&format!("{}/evidence", resolution.endpoint), MAXIMUM_BYTES).ok();
        let status = response.as_ref().map(|response| response.status);
        (response, status)
    })?;
    let answer = answer.ok_or_else(|| both("evidence.off", &[]))?;
    let fault = |status: u16| both("evidence.fault", &[("status", &status.to_string())]);
    let response = answer.value.ok_or_else(|| fault(0))?;
    match response.status {
        200 => render(&response.body).ok_or_else(|| both("evidence.malformed", &[])),
        status @ (401 | 403) if answer.resolution.unidentified => Err(both("status.fault.no-identity", &[("status", &status.to_string())])),
        status => Err(fault(status)),
    }
}

/// 📡️ Asks for the evidence of the checkout at `root`, saying once a second that it still waits and returning as soon as the caller cancels.
pub fn list(root: PathBuf, environment: BTreeMap<String, String>, request: &Request, cancelled: &dyn Fn() -> bool, notice: &mut dyn FnMut(String)) -> Outcome {
    let stop = Arc::new(AtomicBool::new(false));
    let (sender, receiver) = mpsc::channel();
    let stopped = stop.clone();
    std::thread::spawn(move || { let _ = sender.send(fetch(root, Arc::new(environment), stopped)); });
    let mut heard = Instant::now();
    loop {
        match receiver.recv_timeout(Duration::from_millis(50)) {
            Ok(Ok(document)) => return Outcome::Document(document),
            Ok(Err(reason)) => return Outcome::Failed(reason),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Outcome::Failed(both("error.observation", &[])),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if cancelled() { stop.store(true, Ordering::Release); return Outcome::Cancelled; }
        if heard.elapsed() >= Duration::from_secs(1) { notice(progress(request.language.as_deref())); heard = Instant::now(); }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
