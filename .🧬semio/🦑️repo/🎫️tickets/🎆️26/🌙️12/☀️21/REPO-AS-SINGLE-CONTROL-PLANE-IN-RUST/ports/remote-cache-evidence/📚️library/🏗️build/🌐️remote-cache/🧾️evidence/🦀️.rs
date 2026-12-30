//! 🧾️ `repo remote-cache evidence [list]`: the evidence a running cache server keeps of the writes it refused, asked with the signed client of the fleet reader and printed as the TypeScript command prints it. Whatever the local copy of the fleet facts cannot answer is left to that command, which refreshes them.
//!
//! @see ../⌨️command/🟦️.ts `remoteCacheEvidenceV1`
use semio_framework_pack_json::{self as json, JsonMemberPolicy, Value};
use semio_framework_repo_fleet_status_reader_context::{Base, Context};
use semio_framework_repo_fleet_status_reader_fleet::cache_evidence;
use semio_framework_repo_remote_cache_status::definition_validator;
use semio_framework_schema_validator::ValidationControl;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const TEXTS: &str = include_str!("../📖️texts/🔣️.json");
const POLICY: &str = include_str!("../../🔣️policy.json");
const LANGUAGES: [&str; 2] = ["en", "de"];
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
    let texts = parse(TEXTS.as_bytes()).expect("remote-cache texts");
    LANGUAGES.iter().filter(|id| language.is_none_or(|asked| asked == **id))
        .map(|id| texts["messages"]["evidence.progress"][*id].as_str().expect("evidence progress text").to_owned()).collect::<Vec<_>>().join("\n")
}

/// 📋️ The printed `EvidenceList` of a server answer; `None` when it is not a closed list.
pub fn render(body: &[u8]) -> Option<String> {
    let mut document = json::Object::new();
    document.insert("version".to_owned(), 1u64.into());
    document.insert("action".to_owned(), "list".into());
    document.insert("evidence".to_owned(), parse(body)?.as_object()?.get("evidence")?.clone());
    let document = Value::Object(document);
    definition_validator("EvidenceList").validate_value_observing(&document, &ValidationControl::default(), &|| false).ok()?;
    Some(json::to_string_pretty(&document) + "\n")
}

/// 🏁️ How a request ended: with its document, by the caller's cancellation, or undecided.
#[derive(Debug, PartialEq)]
pub enum Outcome { Document(String), Cancelled, Undecided }

/// ⏱️ The time one request may take: the timeout variable of the remote cache, else the policy's.
pub fn timeout(environment: &BTreeMap<String, String>) -> Duration {
    let policy = parse(POLICY.as_bytes()).expect("build policy");
    let remote = &policy["remoteCache"];
    let asked = remote["environment"]["timeoutSeconds"].as_str().and_then(|name| environment.get(name)).and_then(|value| value.parse::<u64>().ok()).filter(|seconds| *seconds > 0);
    Duration::from_secs(asked.or_else(|| remote["defaults"]["timeoutSeconds"].as_u64()).expect("remote-cache timeout"))
}

/// 📡️ Asks for the evidence of the checkout at `root`, saying once a second that it still waits and returning as soon as the caller cancels.
pub fn list(root: PathBuf, environment: BTreeMap<String, String>, request: &Request, cancelled: &dyn Fn() -> bool, notice: &mut dyn FnMut(String)) -> Outcome {
    let limit = timeout(&environment);
    let stop = Arc::new(AtomicBool::new(false));
    let base = Base {
        root, language: request.language.clone().unwrap_or_else(|| LANGUAGES[0].to_owned()),
        now: SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as u64),
        origin: None, worker_origin: None, environment: Arc::new(environment), cancelled: stop.clone(),
    };
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let context = Context::new(&base, Instant::now() + limit);
        let _ = sender.send(cache_evidence(&context, limit, MAXIMUM_BYTES).and_then(|body| render(&body)));
    });
    let mut heard = Instant::now();
    loop {
        match receiver.recv_timeout(Duration::from_millis(50)) {
            Ok(Some(document)) => return Outcome::Document(document),
            Ok(None) | Err(mpsc::RecvTimeoutError::Disconnected) => return Outcome::Undecided,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if cancelled() { stop.store(true, Ordering::Release); return Outcome::Cancelled; }
        if heard.elapsed() >= Duration::from_secs(1) { notice(progress(request.language.as_deref())); heard = Instant::now(); }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
