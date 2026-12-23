//! 🛰️ The local bridge rendezvous — how a `semio-os-mcp` process launched over **stdio** (the one [Design notes](README.md#source-notes-1).

use serde::Deserialize;
use serde::Serialize;
use std::path::Path;
use std::path::PathBuf;
use crate::errors::{GatewayError, GatewayErrorCode};

//#region 🔖️Paths

/// 🏷️ The carrier that points one gateway and one os session at a rendezvous of their own instead of [Design notes](README.md#source-notes-32).
pub const RENDEZVOUS_DIR_ENV: &str = "S_AGENT_BRIDGE_DIR";

/// 🏠️ [`RENDEZVOUS_DIR_ENV`] when it is set, else `~/.semio/agent/bridge` — sibling of `📒️audit`'s
/// `~/.semio/agent/audit`, same cross-platform `HOME`/`USERPROFILE` lookup, no new dependency.
pub fn rendezvous_dir() -> PathBuf {
    match std::env::var(RENDEZVOUS_DIR_ENV) {
        Ok(value) if !value.is_empty() => PathBuf::from(value),
        _ => home_dir().unwrap_or_else(|| PathBuf::from(".")).join(".semio").join("agent").join("bridge"),
    }
}

pub fn sessions_dir() -> PathBuf {
    rendezvous_dir().join("sessions")
}

pub fn offers_dir() -> PathBuf {
    rendezvous_dir().join("offers")
}

/// 📂️ The two leaves of an arbitrary rendezvous root — every function in this facet takes the root
/// explicitly in its `_in` form, so a test drives the REAL layout under its own temporary directory
/// without touching a process-global `HOME` other tests read concurrently.
pub fn sessions_dir_in(root: &Path) -> PathBuf {
    root.join("sessions")
}

pub fn offers_dir_in(root: &Path) -> PathBuf {
    root.join("offers")
}

fn home_dir() -> Option<PathBuf> {
    for variable in ["HOME", "USERPROFILE"] {
        if let Ok(value) = std::env::var(variable) {
            if !value.is_empty() {
                return Some(PathBuf::from(value));
            }
        }
    }
    None
}

//#endregion 🔖️Paths

//#region 🔖️Records

/// 🖥️ One live os session, as the session itself published it. `pid` is the authority: this crate
/// never believes a record whose process is gone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OsSessionRecord {
    pub schema_version: u32,
    pub session_id: String,
    pub pid: u32,
    pub shell_kind: String,
    pub started_at_ms: u64,
}

/// 🎯️ Which shells one offer is for (ticket 26/09/23, G12 session 14c: an offer used to reach every live os session of the
/// machine, and another person's shell attached to a hub agent's gateway). A hub-bound gateway's offer is for the shell of
/// the human whose delegation it runs — the supervisor serves it only to a shell open on that hub and space whose human's
/// own delegation list names the offer's `principal`; a local (folder) gateway's offer is for any shell of this user.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum BridgeOfferScope {
    Hub { hub_origin: String, space_id: String },
    Local,
}

/// 📨️ One live gateway's standing invitation to dial its `/bridge`. `principal` is the principal the gateway acts as — for a
/// delegated agent, `agent:<delegation id>`. Language-neutral rows: `🔗️AgentBridge/🧫️fixtures/🛰️offer-answers/🔣️.json` `select`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BridgeOffer {
    pub schema_version: u32,
    pub url: String,
    pub admission_proof: String,
    pub principal: String,
    pub pid: u32,
    pub published_at_ms: u64,
    pub scope: BridgeOfferScope,
}

impl std::fmt::Debug for BridgeOffer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("BridgeOffer").field("url", &self.url).field("principal", &self.principal).field("pid", &self.pid).field("published_at_ms", &self.published_at_ms).field("scope", &self.scope).finish_non_exhaustive()
    }
}

/// 🏷️ The rendezvous record version both halves write and read (`🔗️AgentBridge/🛰️offer` `AGENT_BRIDGE_RENDEZVOUS_SCHEMA_VERSION`);
/// version 2 gave every offer its [`BridgeOfferScope`].
pub const RENDEZVOUS_SCHEMA_VERSION: u32 = 2;

//#endregion 🔖️Records

//#region 🔖️Liveness

/// 🫀️ Whether `pid` still names a live process. `kill(pid, 0)` on unix; on Windows a process whose
/// pid is gone cannot be opened, and the conservative answer there is "alive" only when the record is
/// young — an unreachable process's stale offer is harmless (a dialer simply fails to connect),
/// while wrongly sweeping a LIVE session's record would blind discovery.
#[cfg(unix)]
pub fn process_is_alive(pid: u32) -> bool {
    unsafe extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }
    match i32::try_from(pid) {
        Ok(pid) => (unsafe { kill(pid, 0) }) == 0,
        Err(_) => false,
    }
}

/// 🫀️ See the unix twin — Windows keeps a record until it ages out rather than probing the process
/// table through a new dependency.
#[cfg(not(unix))]
pub fn process_is_alive(_pid: u32) -> bool {
    true
}

/// ⌛️ How long a session record is believed on a platform with no process probe (the Windows path
/// above). Where the probe is real, the pid is the ONLY authority: a session that has been up for
/// three days is still up, and ageing it out would blind discovery for exactly the long-running
/// sessions an agent most wants to attach to.
pub const SESSION_RECORD_MAX_AGE_MS: u64 = 12 * 60 * 60 * 1000;

/// 🫀️ Whether one record still describes a live session.
#[cfg(unix)]
fn record_is_live(record: &OsSessionRecord) -> bool {
    process_is_alive(record.pid)
}

/// 🫀️ See the unix twin — with no process probe, age is the only signal available.
#[cfg(not(unix))]
fn record_is_live(record: &OsSessionRecord) -> bool {
    now_ms().saturating_sub(record.started_at_ms) <= SESSION_RECORD_MAX_AGE_MS
}

/// 🫀️ Whether one offer's gateway may still serve it — the session rule, applied to offers.
#[cfg(unix)]
fn offer_is_live(offer: &BridgeOffer) -> bool {
    process_is_alive(offer.pid)
}

/// 🫀️ See the unix twin — with no process probe, age is the only signal available.
#[cfg(not(unix))]
fn offer_is_live(offer: &BridgeOffer) -> bool {
    now_ms().saturating_sub(offer.published_at_ms) <= SESSION_RECORD_MAX_AGE_MS
}

pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

//#endregion 🔖️Liveness

//#region 🔖️Discovery

/// 🔎️ Every live os session, newest first, sweeping stale records as it goes. An empty result is the
/// honest "no `dev s` session is running on this machine for this user" — it is never an error, and
/// callers turn it into a typed, retryable diagnostic rather than a silent no-op.
pub fn live_os_sessions() -> Vec<OsSessionRecord> {
    live_os_sessions_in(&rendezvous_dir())
}

/// 🔎️ [`live_os_sessions`] against an explicit rendezvous root.
pub fn live_os_sessions_in(root: &Path) -> Vec<OsSessionRecord> {
    let mut records = Vec::new();
    let Ok(entries) = std::fs::read_dir(sessions_dir_in(root)) else { return records };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(std::ffi::OsStr::to_str) != Some("json") {
            continue;
        }
        let Some(record) = std::fs::read(&path).ok().and_then(|bytes| serde_json::from_slice::<OsSessionRecord>(&bytes).ok()) else {
            let _ = std::fs::remove_file(&path);
            continue;
        };
        if !record_is_live(&record) {
            let _ = std::fs::remove_file(&path);
            continue;
        }
        records.push(record);
    }
    records.sort_by(|left, right| right.started_at_ms.cmp(&left.started_at_ms));
    records
}

//#endregion 🔖️Discovery

//#region 🔖️Offer

/// 🧹️ A published offer that removes its own file on drop — the gateway's exit, clean or not, must
/// not leave a dead `ws://` address behind for a shell to retry forever.
pub struct PublishedBridgeOffer {
    pub path: PathBuf,
    pub offer: BridgeOffer,
}

impl PublishedBridgeOffer {
    pub fn offer(&self) -> &BridgeOffer {
        &self.offer
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 🔁️ Rewrites the offer with a fresh admission proof; everything a shell selects an offer by stays.
    pub fn renew(&mut self, admission_proof: String) -> Result<(), GatewayError> {
        let offer = BridgeOffer { admission_proof, ..self.offer.clone() };
        write_offer(&self.path, &offer)?;
        self.offer = offer;
        Ok(())
    }
}

impl Drop for PublishedBridgeOffer {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// 📤️ Writes `offer` into `~/.semio/agent/bridge/offers/<pid>.json`, owner-only, atomically
/// (write-temp-then-rename, so a dialer never reads a half-written record).
pub fn publish_offer(offer: BridgeOffer) -> Result<PublishedBridgeOffer, GatewayError> {
    publish_offer_in(&rendezvous_dir(), offer)
}

/// 📤️ [`publish_offer`] against an explicit rendezvous root.
pub fn publish_offer_in(root: &Path, offer: BridgeOffer) -> Result<PublishedBridgeOffer, GatewayError> {
    let directory = offers_dir_in(root);
    std::fs::create_dir_all(&directory).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("cannot create bridge rendezvous directory `{}`: {error}", directory.display())))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700)).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("cannot restrict bridge rendezvous directory `{}`: {error}", directory.display())))?;
    }
    sweep_dead_offers_in(&directory);
    let path = directory.join(format!("{}.json", offer.pid));
    write_offer(&path, &offer)?;
    Ok(PublishedBridgeOffer { path, offer })
}

fn write_offer(path: &Path, offer: &BridgeOffer) -> Result<(), GatewayError> {
    let temporary = path.with_extension("json.partial");
    let bytes = serde_json::to_vec_pretty(offer).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, error.to_string()))?;
    write_owner_only(&temporary, &bytes)?;
    std::fs::rename(&temporary, path).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("cannot publish bridge offer `{}`: {error}", path.display())))
}

/// 🧹️ Removes every offer whose gateway is gone, and every unreadable one. A gateway stopped by a
/// signal never runs [`PublishedBridgeOffer`]'s `Drop`, so the next gateway to publish sweeps what
/// it left — the same rule [`live_os_sessions_in`] applies to session records.
fn sweep_dead_offers_in(directory: &Path) {
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(std::ffi::OsStr::to_str) != Some("json") {
            continue;
        }
        let live = std::fs::read(&path).ok().and_then(|bytes| serde_json::from_slice::<BridgeOffer>(&bytes).ok()).is_some_and(|offer| offer_is_live(&offer));
        if !live {
            let _ = std::fs::remove_file(&path);
        }
    }
}

fn write_owner_only(path: &Path, bytes: &[u8]) -> Result<(), GatewayError> {
    crate::owner_only::write_owner_only(path, bytes).map_err(|reason| GatewayError::new(GatewayErrorCode::Internal, reason))
}

//#endregion 🔖️Offer

//#region 🔖️Dialing

/// 📏️ Most bytes one offer record may hold.
pub const OFFER_MAX_BYTES: u64 = 16 * 1024;

/// 📏️ Most bytes one admission proof may hold.
pub const ADMISSION_PROOF_MAX_BYTES: usize = 2048;

/// 🚧️ Why a native shell refuses one offer file. Language-neutral rows and the EN/DE sentences:
/// `🛰️rendezvous/🧫️fixtures/🔐️offer-admission/🔣️.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OfferRefusal {
    FileName,
    FileKind,
    Oversized,
    SharedLink,
    Exposed,
    ForeignOwner,
    Unreadable,
    Malformed,
    Endpoint,
    Proof,
    PublisherGone,
}

impl OfferRefusal {
    pub const ALL: [Self; 11] = [Self::FileName, Self::FileKind, Self::Oversized, Self::SharedLink, Self::Exposed, Self::ForeignOwner, Self::Unreadable, Self::Malformed, Self::Endpoint, Self::Proof, Self::PublisherGone];

    /// 🏷️ The stable code of this refusal.
    pub fn code(self) -> &'static str {
        match self {
            Self::FileName => "offer.file-name",
            Self::FileKind => "offer.file-kind",
            Self::Oversized => "offer.oversized",
            Self::SharedLink => "offer.shared-link",
            Self::Exposed => "offer.exposed",
            Self::ForeignOwner => "offer.foreign-owner",
            Self::Unreadable => "offer.unreadable",
            Self::Malformed => "offer.malformed",
            Self::Endpoint => "offer.endpoint",
            Self::Proof => "offer.proof",
            Self::PublisherGone => "offer.publisher-gone",
        }
    }

    /// 🗣️ The English and the German sentence of this refusal.
    pub fn sentences(self) -> (&'static str, &'static str) {
        match self {
            Self::FileName => ("The file is not named after its publisher.", "Die Datei ist nicht nach ihrem Herausgeber benannt."),
            Self::FileKind => ("The offer is not a regular file.", "Das Angebot ist keine reguläre Datei."),
            Self::Oversized => ("The offer file is too large.", "Die Angebotsdatei ist zu groß."),
            Self::SharedLink => ("The offer file has more than one hard link.", "Die Angebotsdatei hat mehr als einen Hardlink."),
            Self::Exposed => ("Other accounts can access the offer file.", "Andere Konten können auf die Angebotsdatei zugreifen."),
            Self::ForeignOwner => ("The offer file belongs to another account.", "Die Angebotsdatei gehört einem anderen Konto."),
            Self::Unreadable => ("The offer file cannot be read.", "Die Angebotsdatei ist nicht lesbar."),
            Self::Malformed => ("The offer file holds no offer of this version.", "Die Angebotsdatei enthält kein Angebot dieser Version."),
            Self::Endpoint => ("The offered address is not a loopback bridge.", "Die angebotene Adresse ist keine lokale Bridge."),
            Self::Proof => ("The offered admission proof is invalid.", "Der angebotene Zugangsnachweis ist ungültig."),
            Self::PublisherGone => ("The process that published the offer no longer runs.", "Der Prozess, der das Angebot veröffentlicht hat, läuft nicht mehr."),
        }
    }
}

/// 🎯️ Which shell asks: its hub origin, the space it has open and the agent principals its own human delegated there
/// (`🔗️AgentBridge/🛰️offer` `AgentBridgeOfferScopeV1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShellOfferScope {
    pub hub_origin: String,
    pub space_id: String,
    pub agent_principal_ids: Vec<String>,
}

/// 🔁️ The offer a shell of `scope` may dial (`selectAgentBridgeOfferV1`): the newest hub offer for its hub, space and
/// agents, else the newest local one.
pub fn select_offer<'a>(offers: impl IntoIterator<Item = &'a BridgeOffer>, scope: Option<&ShellOfferScope>) -> Option<&'a BridgeOffer> {
    let origin = |value: &str| value.trim_end_matches('/').to_owned();
    let mut hub: Option<&BridgeOffer> = None;
    let mut local: Option<&BridgeOffer> = None;
    for offer in offers {
        let slot = match &offer.scope {
            BridgeOfferScope::Local => &mut local,
            BridgeOfferScope::Hub { hub_origin, space_id } => match scope {
                Some(scope) if origin(hub_origin) == origin(&scope.hub_origin) && *space_id == scope.space_id && scope.agent_principal_ids.contains(&offer.principal) => &mut hub,
                _ => continue,
            },
        };
        if slot.is_none_or(|best| offer.published_at_ms > best.published_at_ms) {
            *slot = Some(offer);
        }
    }
    hub.or(local)
}

/// 🔓️ Whether `url` is exactly a `ws://127.0.0.1:<port>/bridge` address, the only shape a gateway publishes.
pub fn is_loopback_bridge_url(url: &str) -> bool {
    url.strip_prefix("ws://127.0.0.1:").and_then(|rest| rest.strip_suffix("/bridge")).is_some_and(|port| !port.starts_with('0') && port.bytes().all(|byte| byte.is_ascii_digit()) && port.parse::<u16>().is_ok_and(|port| port != 0))
}

/// 🔑️ Whether `proof` is a bounded websocket subprotocol token.
pub fn is_admission_proof(proof: &str) -> bool {
    !proof.is_empty() && proof.len() <= ADMISSION_PROOF_MAX_BYTES && proof.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

#[cfg(unix)]
fn check_offer_metadata(metadata: &std::fs::Metadata) -> Result<(), OfferRefusal> {
    use std::os::unix::fs::MetadataExt;
    unsafe extern "C" {
        fn geteuid() -> u32;
    }
    if metadata.nlink() != 1 {
        Err(OfferRefusal::SharedLink)
    } else if metadata.uid() != unsafe { geteuid() } {
        Err(OfferRefusal::ForeignOwner)
    } else if metadata.mode() & 0o077 != 0 {
        Err(OfferRefusal::Exposed)
    } else {
        Ok(())
    }
}

#[cfg(windows)]
fn hard_links(file: &std::fs::File) -> Option<u32> {
    use std::os::windows::io::AsRawHandle;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandle(file: *mut std::ffi::c_void, information: *mut [u32; 13]) -> i32;
    }
    let mut information = [0_u32; 13];
    (unsafe { GetFileInformationByHandle(file.as_raw_handle().cast(), &mut information) } != 0).then_some(information[10])
}

/// 📥️ Reads one offer file as a native shell admits it: a regular, singly linked, size-bounded file that only this
/// account can access, named after its still running publisher, offering a loopback bridge.
pub fn read_dialable_offer(path: &Path) -> Result<BridgeOffer, OfferRefusal> {
    use std::io::Read;
    let before = std::fs::symlink_metadata(path).map_err(|_| OfferRefusal::Unreadable)?;
    if !before.file_type().is_file() {
        return Err(OfferRefusal::FileKind);
    }
    if before.len() > OFFER_MAX_BYTES {
        return Err(OfferRefusal::Oversized);
    }
    #[cfg(unix)]
    check_offer_metadata(&before)?;
    #[cfg(windows)]
    crate::owner_only::verify_owner_only(path).map_err(|_| OfferRefusal::Exposed)?;
    let file = std::fs::File::open(path).map_err(|_| OfferRefusal::Unreadable)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let opened = file.metadata().map_err(|_| OfferRefusal::Unreadable)?;
        check_offer_metadata(&opened)?;
        if (opened.dev(), opened.ino()) != (before.dev(), before.ino()) {
            return Err(OfferRefusal::FileKind);
        }
    }
    #[cfg(windows)]
    if hard_links(&file) != Some(1) {
        return Err(OfferRefusal::SharedLink);
    }
    let mut bytes = Vec::new();
    file.take(OFFER_MAX_BYTES + 1).read_to_end(&mut bytes).map_err(|_| OfferRefusal::Unreadable)?;
    if bytes.len() as u64 > OFFER_MAX_BYTES {
        return Err(OfferRefusal::Oversized);
    }
    let offer = serde_json::from_slice::<BridgeOffer>(&bytes).map_err(|_| OfferRefusal::Malformed)?;
    if offer.schema_version != RENDEZVOUS_SCHEMA_VERSION {
        return Err(OfferRefusal::Malformed);
    }
    if path.file_name().and_then(std::ffi::OsStr::to_str) != Some(format!("{}.json", offer.pid).as_str()) {
        return Err(OfferRefusal::FileName);
    }
    if !is_loopback_bridge_url(&offer.url) {
        return Err(OfferRefusal::Endpoint);
    }
    if !is_admission_proof(&offer.admission_proof) {
        return Err(OfferRefusal::Proof);
    }
    if !semio_framework_process_identity::process_start(u64::from(offer.pid)).is_some_and(|started_at_ms| started_at_ms <= offer.published_at_ms) {
        return Err(OfferRefusal::PublisherGone);
    }
    Ok(offer)
}

/// 🔎️ The offer a shell of `scope` may dial under `root`, and every offer file refused on the way. It never removes a file.
pub fn dialable_offer_in(root: &Path, scope: Option<&ShellOfferScope>) -> (Option<BridgeOffer>, Vec<(String, OfferRefusal)>) {
    let mut offers = Vec::new();
    let mut refused = Vec::new();
    for entry in std::fs::read_dir(offers_dir_in(root)).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.extension().and_then(std::ffi::OsStr::to_str) != Some("json") {
            continue;
        }
        match read_dialable_offer(&path) {
            Ok(offer) => offers.push(offer),
            Err(refusal) => refused.push((entry.file_name().to_string_lossy().into_owned(), refusal)),
        }
    }
    refused.sort();
    (select_offer(&offers, scope).cloned(), refused)
}

//#endregion 🔖️Dialing

//#region 🔖️SessionPublication

/// 🖥️ A published session record that removes its own file on drop.
pub struct PublishedOsSession {
    path: PathBuf,
}

impl Drop for PublishedOsSession {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// 📤️ Registers this process as a live os session, `<root>/sessions/<pid>.json`, owner-only and atomically.
pub fn publish_os_session_in(root: &Path, session_id: &str, shell_kind: &str) -> Result<PublishedOsSession, GatewayError> {
    let directory = sessions_dir_in(root);
    std::fs::create_dir_all(&directory).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("cannot create bridge rendezvous directory `{}`: {error}", directory.display())))?;
    let record = OsSessionRecord { schema_version: RENDEZVOUS_SCHEMA_VERSION, session_id: session_id.to_owned(), pid: std::process::id(), shell_kind: shell_kind.to_owned(), started_at_ms: now_ms() };
    let path = directory.join(format!("{}.json", record.pid));
    let temporary = directory.join(format!("{}.json.partial", record.pid));
    let bytes = serde_json::to_vec_pretty(&record).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, error.to_string()))?;
    write_owner_only(&temporary, &bytes)?;
    std::fs::rename(&temporary, &path).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("cannot register os session `{}`: {error}", path.display())))?;
    Ok(PublishedOsSession { path })
}

//#endregion 🔖️SessionPublication

//#region 🔖️AdmissionProof

/// 🔑️ A fresh per-process admission proof — the value a dialer must present as the SECOND websocket
/// subprotocol (`semio.mcp.bridge.v1`, `<proof>`). Entropy comes from `std`'s own OS-seeded
/// `RandomState` (the same source `HashMap`'s DoS resistance stands on), mixed with the process id
/// and a high-resolution instant, then run through the repo's own hash — no external dependency, and
/// cross-platform by construction.
pub fn mint_admission_proof() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut material = Vec::with_capacity(48);
    for _ in 0..3 {
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        hasher.write_u64(now_ms());
        material.extend_from_slice(&hasher.finish().to_le_bytes());
    }
    material.extend_from_slice(&std::process::id().to_le_bytes());
    material.extend_from_slice(&std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos().to_le_bytes());
    framework_hash::hash_bytes(&material)[..32].to_owned()
}

//#endregion 🔖️AdmissionProof

//#region 🧪️Tests
//#endregion 🧪️Tests
