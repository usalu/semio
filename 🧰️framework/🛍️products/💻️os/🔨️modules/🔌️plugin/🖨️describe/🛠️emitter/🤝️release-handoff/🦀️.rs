//! 🤝️ The sealed handoff of a release emitter: one request nonce carried only by one admitted job attempt, the exact reply echo and the artifact generation derived from it. The caller authority and the nonce source are ports.
//! @see ../🧬️schema/🔣️.json

use crate::contract::{closed, emitter_request, is_digest, is_version, text, ArtifactLimits, ArtifactRequest, Intent, Mode, Platform};
use crate::path::join;
use crate::text::Text;
use semio_framework_io_ordered_json::Json;
use std::collections::BTreeSet;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

/// 🤝️ The constants of `definitions.Protocol`.
pub struct Handoff { pub environment: String, pub namespace: String, pub file: String, pub maximum_bytes: u64 }

/// 🤝️ The handoff constants, read from the embedded schema.
pub fn protocol() -> Handoff {
    let schema = Json::parse(SCHEMA).expect("the handoff schema is valid JSON");
    let constant = schema.get("definitions").and_then(|rows| rows.get("Protocol")).and_then(|row| row.get("const")).expect("protocol");
    let word = |key: &str| constant.get(key).and_then(Json::as_str).expect("protocol text").to_owned();
    Handoff { environment: word("environment"), namespace: word("namespace"), file: word("file"), maximum_bytes: constant.get("maximumBytes").and_then(Json::as_f64).expect("limit") as u64 }
}

/// 🪪️ One request: the nonce of an attempt, the digest of its caller and the platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request { pub id: String, pub caller_sha256: String, pub platform: Platform }

/// 🔏️ The three actual compiler artifact identities a release emitter reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence { pub platform: Platform, pub binary_sha256: String, pub receipt_sha256: String, pub index_sha256: String }

impl Request {
    pub fn json(&self) -> Json { Json::obj().with("version", Json::Int(1)).with("id", Json::str(&self.id)).with("callerSha256", Json::str(&self.caller_sha256)).with("platform", Json::str(self.platform.as_str())) }
}

fn refusal(en: &str, de: &str) -> Text { Text::new(en, de) }

fn read_request(value: &Json) -> Option<Request> {
    closed(value, &["version", "id", "callerSha256", "platform"]).filter(|_| is_version(value.get("version")))?;
    let id = text(value, "id").filter(|id| id.len() == 32 && is_digest(&format!("{id}{id}")))?;
    Some(Request { id: id.to_owned(), caller_sha256: text(value, "callerSha256").filter(|digest| is_digest(digest))?.to_owned(), platform: Platform::parse(text(value, "platform")?)? })
}

fn read_evidence(value: &Json) -> Option<Evidence> {
    closed(value, &["version", "mode", "platform", "binarySha256", "receiptSha256", "indexSha256"]).filter(|_| is_version(value.get("version")) && text(value, "mode") == Some("release"))?;
    let digest = |key: &str| text(value, key).filter(|digest| is_digest(digest)).map(str::to_owned);
    Some(Evidence { platform: Platform::parse(text(value, "platform")?)?, binary_sha256: digest("binarySha256")?, receipt_sha256: digest("receiptSha256")?, index_sha256: digest("indexSha256")? })
}

/// 🏷️ Reads a closed release request.
pub fn request(value: &Json) -> Result<Request, Text> {
    read_request(value).ok_or_else(|| refusal("Closed descriptor emitter release request required", "Geschlossene Release-Anfrage des Deskriptor-Emitters erforderlich"))
}

/// 📁️ Derives the generation from an attempt nonce under the admitted products owner.
pub fn artifact_request(products_root: &str, value: &Json, limits: ArtifactLimits) -> Result<ArtifactRequest, Text> {
    let request = request(value)?;
    let original = emitter_request(products_root, &Intent { mode: Mode::Release, platform: request.platform }, limits)?;
    Ok(ArtifactRequest { owner: format!("{}:{}", original.owner, request.id), path: join(&[products_root, &protocol().namespace, &request.id]), ..original })
}

/// 🔏️ Reads the exact request echo and the three actual compiler artifact identities.
pub fn read_reply(value: &Json, expected: &Request) -> Result<Evidence, Text> {
    let parsed = closed(value, &["request", "evidence"]).and_then(|_| Some((read_request(value.get("request")?)?, read_evidence(value.get("evidence")?)?)));
    let (echo, evidence) = parsed.ok_or_else(|| refusal("Closed sealed descriptor emitter release reply required", "Geschlossene versiegelte Release-Antwort des Deskriptor-Emitters erforderlich"))?;
    if echo.id != expected.id || echo.caller_sha256 != expected.caller_sha256 || echo.platform != expected.platform || evidence.platform != expected.platform {
        return Err(refusal("Descriptor emitter reply differs from the exact admitted release request", "Die Antwort des Deskriptor-Emitters weicht von der genau zugelassenen Release-Anfrage ab"));
    }
    Ok(evidence)
}

/// 🚦️ Accepts a settled provider only after receipt verification, including a structured restart after the seal.
pub fn job_accepts(exit: i32, restart_exit: i32, sealed: bool) -> bool { sealed && (exit == 0 || exit == restart_exit) }

/// 🛂️ The authority of one admitted release job: the digest of its caller, the host platform, a fresh nonce and the check that the job is still the issued one.
pub trait ReleaseAuthority {
    fn caller_sha256(&self) -> Result<String, Text>;
    fn platform(&self) -> Platform;
    fn nonce(&self) -> String;
    fn admitted(&self) -> Result<(), Text>;
    fn verify(&self, request: &Request) -> bool;
}

/// 🧵️ Carries one accepted producer through the subsequent descriptor stages of a driver.
pub struct ReleaseJob<'a> { authority: &'a dyn ReleaseAuthority, restart_exit: i32, issued: Vec<Request>, selected: Option<Request> }

/// 🧵️ One attempt: the request it carries and the settlement of its exit code.
pub struct Attempt<'a, 'b> { job: &'b mut ReleaseJob<'a>, request: Request }

impl<'a> ReleaseJob<'a> {
    pub fn new(authority: &'a dyn ReleaseAuthority, restart_exit: i32) -> Self { Self { authority, restart_exit, issued: Vec::new(), selected: None } }

    pub fn requests(&self) -> &[Request] { &self.issued }

    pub fn selected(&self) -> Result<&Request, Text> {
        self.selected.as_ref().ok_or_else(|| refusal("Sealed release descriptor emitter prerequisite required", "Versiegelte Release-Voraussetzung des Deskriptor-Emitters erforderlich"))
    }

    /// 🪪️ Issues one fresh nonce carried only by this admitted release job attempt.
    pub fn attempt(&mut self) -> Result<Attempt<'a, '_>, Text> {
        self.authority.admitted()?;
        let request = Request { id: self.authority.nonce(), caller_sha256: self.authority.caller_sha256()?, platform: self.authority.platform() };
        self.issued.push(request.clone());
        Ok(Attempt { job: self, request })
    }

    pub fn distinct_requests(&self) -> usize { self.issued.iter().map(|request| &request.id).collect::<BTreeSet<_>>().len() }
}

impl Attempt<'_, '_> {
    pub fn request(&self) -> &Request { &self.request }

    /// 🧭️ Settles the exit code of the producer: a foreign failure passes through, a sealed same-request reply selects the request, an unsealed clean exit is refused.
    pub fn settle(self, exit: i32) -> Result<i32, Text> {
        self.job.authority.admitted()?;
        if exit != 0 && exit != self.job.restart_exit { return Ok(exit); }
        let accepted = self.job.authority.verify(&self.request);
        if !job_accepts(exit, self.job.restart_exit, accepted) {
            return if exit == 0 { Err(refusal("Release descriptor emitter exited without a sealed same-request reply", "Der Release-Deskriptor-Emitter endete ohne versiegelte Antwort auf dieselbe Anfrage")) } else { Ok(exit) };
        }
        if self.job.selected.is_none() { self.job.selected = Some(self.request); }
        Ok(0)
    }
}
