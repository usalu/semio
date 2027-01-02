//! 🧬️ Session-private native generation channel bootstrap.

use std::sync::OnceLock;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire { schema: String, port: u16, capability: String }

/// 🪪️ A loopback-only broker credential, retained privately for this renderer session.
pub struct NativeGenerationChannel { port: u16, capability: [u8; 64] }

impl NativeGenerationChannel {
    /// ✅️ Admits the bounded bootstrap issued over the private inherited pipe.
    pub fn parse(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.is_empty() || bytes.len() > 512 { return Err("native generation bootstrap size"); }
        let wire: Wire = serde_json::from_slice(bytes).map_err(|_| "native generation bootstrap syntax")?;
        let mut secret = wire.capability.into_bytes();
        let valid = wire.schema == "semio.native.generation-channel/v1" && wire.port != 0 && secret.len() == 64 && secret.iter().all(|byte| byte.is_ascii_digit() || matches!(*byte, b'a'..=b'f'));
        let mut capability = [0; 64];
        if valid { capability.copy_from_slice(&secret); }
        secret.fill(0);
        if !valid { return Err("native generation bootstrap identity"); }
        Ok(Self { port: wire.port, capability })
    }
}

impl Drop for NativeGenerationChannel {
    fn drop(&mut self) { self.capability.fill(0); }
}

/// 🧾️ One producer-owned immutable component model in a complete native offer.
#[derive(Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeGenerationModule { pub plugin_id: String, pub package_id: String, pub wasm_sha256: String, pub semantic_descriptor_sha256: String, pub root: String, pub consumes: Vec<String> }

/// 📦️ A bounded candidate group whose producer keeps each model leased.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeGenerationOffer { pub schema: String, pub offer_id: String, pub profile: String, pub modules: Vec<NativeGenerationModule> }

fn lowercase_hex(value: &str, len: usize) -> bool { value.len() == len && value.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f')) }
fn kebab(value: &str) -> bool { !value.is_empty() && value.split('-').all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())) }

impl NativeGenerationOffer {
    /// ✅️ Admits the bounded wire shape and rejects duplicate plugin membership.
    pub fn parse(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.is_empty() || bytes.len() > 128 * 1024 { return Err("native generation offer size"); }
        let offer: Self = serde_json::from_slice(bytes).map_err(|_| "native generation offer syntax")?;
        if offer.schema != "semio.native.generation-offer/v1" || !lowercase_hex(&offer.offer_id, 32) || !matches!(offer.profile.as_str(), "prototype" | "release") || offer.modules.is_empty() || offer.modules.len() > 128 { return Err("native generation offer identity"); }
        let mut plugins = std::collections::BTreeSet::new();
        for module in &offer.modules {
            let package = module.package_id.strip_prefix("semio:").unwrap_or("");
            if module.plugin_id.len() > 64 || !kebab(&module.plugin_id) || module.package_id.len() > 256 || !kebab(package) || !plugins.insert(&module.plugin_id) || !lowercase_hex(&module.wasm_sha256, 64) || !lowercase_hex(&module.semantic_descriptor_sha256, 64) || module.root.is_empty() || module.root.chars().count() > 224 || module.root.chars().any(char::is_control) || module.consumes.len() > 128 { return Err("native generation module identity"); }
            let mut topics = std::collections::BTreeSet::new();
            if module.consumes.iter().any(|topic| topic.is_empty() || topic.chars().count() > 256 || !topics.insert(topic)) { return Err("native generation topics"); }
        }
        Ok(offer)
    }

    /// 📂️ Requires every offered model root to be absolute on this host.
    pub fn validate_native_paths(&self) -> Result<(), &'static str> {
        if self.modules.iter().all(|module| std::path::Path::new(&module.root).is_absolute()) { Ok(()) } else { Err("native generation root is not absolute") }
    }
}

static DEFERRED_POLL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static CAPACITY_WAITING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CapacityWait { schema: String, reason: String }

fn is_capacity_wait(bytes: &[u8]) -> bool {
    bytes.len() <= 512 && serde_json::from_slice::<CapacityWait>(bytes).is_ok_and(|wait| wait.schema == "semio.native.generation-wait/v1" && wait.reason == "retained-generations")
}

fn set_capacity_waiting(waiting: bool) {
    if CAPACITY_WAITING.swap(waiting, std::sync::atomic::Ordering::AcqRel) != waiting { crate::wake_host(); }
}

/// ⏳️ Whether a newer generation waits for an older retained model group to retire.
pub fn capacity_waiting() -> bool { healthy() && CAPACITY_WAITING.load(std::sync::atomic::Ordering::Acquire) }


const PENDING: u8 = 0;
const ACCEPTED: u8 = 1;
const FAILED: u8 = 2;

struct LeaseSlot {
    id: String, profile: String, modules: Vec<NativeGenerationModule>, healthy: std::sync::Arc<std::sync::atomic::AtomicBool>, phase: std::sync::atomic::AtomicU8, accept: std::sync::atomic::AtomicBool, released: std::sync::atomic::AtomicBool, waker: std::sync::Mutex<Option<std::task::Waker>>,
}

/// 🪢️ One retained producer generation. Its final drop requests rejection or retirement.
pub struct NativeModelLease { slot: std::sync::Arc<LeaseSlot> }

impl NativeModelLease {
    /// 🪪️ Checks that this exact component identity belongs to the held producer offer.
    pub fn authorizes(&self, plugin: &str, package: &str, wasm: &str, descriptor: &str, root: &std::path::Path, profile: &str, consumes: &[String]) -> bool {
        use std::sync::atomic::Ordering;
        self.slot.healthy.load(Ordering::Acquire) && !self.slot.released.load(Ordering::Acquire) && self.slot.phase.load(Ordering::Acquire) != FAILED && self.slot.profile == profile
            && self.slot.modules.iter().any(|module| module.plugin_id == plugin && module.package_id == package && module.wasm_sha256 == wasm && module.semantic_descriptor_sha256 == descriptor && std::path::Path::new(&module.root) == root && module.consumes.as_slice() == consumes)
    }

    /// 🔒️ Whether this accepted model is still backed by a live producer authority.
    pub fn is_active(&self) -> bool {
        use std::sync::atomic::Ordering;
        self.slot.healthy.load(Ordering::Acquire) && !self.slot.released.load(Ordering::Acquire) && self.slot.phase.load(Ordering::Acquire) == ACCEPTED
    }

    /// 🪪️ Checks the live lease against the exact actor source identity.
    pub fn is_active_for(&self, plugin: &str, path: &std::path::Path, digest: &[u8; 32]) -> bool {
        self.is_active() && self.matches_source(plugin, path, digest)
    }

    /// 🪪️ Checks the accepted package and component identity against its retained offer.
    pub fn is_active_identity(&self, plugin: &str, package: &str, path: &std::path::Path, digest: &str) -> bool {
        self.is_active() && self.slot.modules.iter().any(|module| module.plugin_id == plugin && module.package_id == package && module.wasm_sha256 == digest && path.strip_prefix(&module.root).is_ok_and(|component| component == std::path::Path::new("📦️component.wasm")))
    }

    /// 🧩️ Resolves an extension only inside this accepted immutable producer group.
    pub fn active_source(&self, plugin: &str) -> Option<(std::path::PathBuf, [u8; 32])> {
        if !self.is_active() { return None; }
        let module = self.slot.modules.iter().find(|module| module.plugin_id == plugin)?;
        let mut digest = [0; 32];
        for (byte, pair) in digest.iter_mut().zip(module.wasm_sha256.as_bytes().chunks_exact(2)) {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
        }
        Some((std::path::Path::new(&module.root).join("📦️component.wasm"), digest))
    }

    /// 🔍️ Allows preflight of a pending or accepted model while its producer remains healthy.
    pub fn is_usable_for(&self, plugin: &str, path: &std::path::Path, digest: &[u8; 32]) -> bool {
        use std::sync::atomic::Ordering;
        self.slot.healthy.load(Ordering::Acquire) && !self.slot.released.load(Ordering::Acquire) && self.slot.phase.load(Ordering::Acquire) != FAILED && self.matches_source(plugin, path, digest)
    }

    fn matches_source(&self, plugin: &str, path: &std::path::Path, digest: &[u8; 32]) -> bool {
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        self.slot.modules.iter().any(|module| module.plugin_id == plugin && module.wasm_sha256 == hex && std::path::Path::new(&module.root).join("📦️component.wasm") == path)
    }

    /// ✅️ Waits for the producer to retain this generation as accepted.
    pub async fn accept(&self) -> Result<(), String> {
        use std::sync::atomic::Ordering;
        self.slot.accept.store(true, Ordering::Release);
        std::future::poll_fn(|cx| {
            if !self.slot.healthy.load(Ordering::Acquire) { return std::task::Poll::Ready(Err("native generation authority unavailable".into())); }
            match self.slot.phase.load(Ordering::Acquire) {
                ACCEPTED => std::task::Poll::Ready(Ok(())),
                FAILED => std::task::Poll::Ready(Err("native generation acceptance failed".into())),
                _ => {
                    *self.slot.waker.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(cx.waker().clone());
                    match self.slot.phase.load(Ordering::Acquire) {
                        ACCEPTED => std::task::Poll::Ready(Ok(())),
                        FAILED => std::task::Poll::Ready(Err("native generation acceptance failed".into())),
                        _ => std::task::Poll::Pending,
                    }
                }
            }
        }).await
    }
}

impl Drop for NativeModelLease {
    fn drop(&mut self) { self.slot.released.store(true, std::sync::atomic::Ordering::Release); }
}

/// 📬️ An offer and its shared producer lease.
pub struct HeldNativeOffer { pub offer: NativeGenerationOffer, pub lease: std::sync::Arc<NativeModelLease> }

struct BrokerState { offer: Option<HeldNativeOffer>, slots: Vec<std::sync::Arc<LeaseSlot>> }

struct Broker { channel: NativeGenerationChannel, state: std::sync::Mutex<BrokerState>, healthy: std::sync::Arc<std::sync::atomic::AtomicBool>, last_contact: std::sync::Mutex<std::time::Instant> }

impl Broker {
    fn request(&self, method: &str, path: &str, maximum: usize) -> Result<(u16, Vec<u8>), ()> {
        use std::io::{Read, Write};
        let address = std::net::SocketAddr::from((std::net::Ipv4Addr::LOCALHOST, self.channel.port));
        let timeout = std::time::Duration::from_millis(500);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let mut stream = std::net::TcpStream::connect_timeout(&address, timeout).map_err(|_| ())?;
        stream.set_read_timeout(Some(timeout)).map_err(|_| ())?;
        stream.set_write_timeout(Some(timeout)).map_err(|_| ())?;
        write!(stream, "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer ", self.channel.port).map_err(|_| ())?;
        stream.write_all(&self.channel.capability).map_err(|_| ())?;
        stream.write_all(b"\r\nConnection: close\r\nContent-Length: 0\r\n\r\n").map_err(|_| ())?;
        let mut header = Vec::new();
        while !header.ends_with(b"\r\n\r\n") {
            if header.len() >= 8192 || std::time::Instant::now() >= deadline { return Err(()); }
            let mut byte = [0; 1]; stream.read_exact(&mut byte).map_err(|_| ())?; header.push(byte[0]);
        }
        let header = std::str::from_utf8(&header).map_err(|_| ())?;
        let mut lines = header.split("\r\n");
        let status_line = lines.next().ok_or(())?;
        if !status_line.starts_with("HTTP/1.1 ") && !status_line.starts_with("HTTP/1.0 ") { return Err(()); }
        let status = status_line.split_whitespace().nth(1).and_then(|value| value.parse::<u16>().ok()).ok_or(())?;
        let mut length = None;
        for line in lines.filter(|line| !line.is_empty()) {
            let (name, value) = line.split_once(':').ok_or(())?;
            if name.eq_ignore_ascii_case("transfer-encoding") { return Err(()); }
            if name.eq_ignore_ascii_case("content-length") { if length.is_some() { return Err(()); } length = Some(value.trim().parse::<usize>().map_err(|_| ())?); }
        }
        let length = length.unwrap_or(0);
        if length > maximum || (status == 200 && length == 0) { return Err(()); }
        let mut body = vec![0; length];
        let mut read = 0;
        while read < length {
            if std::time::Instant::now() >= deadline { return Err(()); }
            let count = stream.read(&mut body[read..]).map_err(|_| ())?;
            if count == 0 { return Err(()); }
            read += count;
        }
        if matches!(status, 200 | 204 | 404 | 409 | 429) { *self.last_contact.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = std::time::Instant::now(); }
        Ok((status, body))
    }

    fn wake(slot: &LeaseSlot) {
        if let Some(waker) = slot.waker.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() { waker.wake(); }
    }

    fn authority_expired(&self) -> bool {
        use std::sync::atomic::Ordering;
        if self.last_contact.lock().unwrap_or_else(std::sync::PoisonError::into_inner).elapsed() < std::time::Duration::from_secs(5) { return false; }
        self.healthy.store(false, Ordering::Release);
        set_capacity_waiting(false);
        let slots = {
            let mut state = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            state.offer.take();
            state.slots.clone()
        };
        for slot in slots {
            if slot.phase.load(Ordering::Acquire) == PENDING { slot.phase.store(FAILED, Ordering::Release); Self::wake(&slot); }
        }
        crate::wake_host();
        true
    }

    fn maintain_authority(&self) -> bool {
        if self.authority_expired() { return false; }
        let heartbeat_due = self.last_contact.lock().unwrap_or_else(std::sync::PoisonError::into_inner).elapsed() >= std::time::Duration::from_secs(1);
        if heartbeat_due { let _ = self.request("GET", "/v1/ping", 0); }
        !self.authority_expired()
    }

    fn run(&self) {
        use std::sync::atomic::Ordering;
        loop {
            if !self.maintain_authority() { return; }
            let slots = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).slots.clone();
            for slot in slots {
                if !self.maintain_authority() { return; }
                let phase = slot.phase.load(Ordering::Acquire);
                let released = slot.released.load(Ordering::Acquire);
                let action = if released && phase == ACCEPTED { Some("retire") } else if phase == PENDING && slot.accept.load(Ordering::Acquire) { Some("accept") } else if released && phase == PENDING { Some("reject") } else { None };
                let Some(action) = action else { continue; };
                let path = format!("/v1/{action}/{}", slot.id);
                match self.request("POST", &path, 0) {
                    Ok((204, _)) if action == "accept" => { slot.phase.store(ACCEPTED, Ordering::Release); Self::wake(&slot); }
                    Ok((204 | 404, _)) if action != "accept" => { self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).slots.retain(|candidate| !std::sync::Arc::ptr_eq(candidate, &slot)); }
                    Ok((409, _)) if action == "accept" => {
                        slot.phase.store(FAILED, Ordering::Release); Self::wake(&slot);
                        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).slots.retain(|candidate| !std::sync::Arc::ptr_eq(candidate, &slot));
                    }
                    _ => {}
                }
            }
            let can_offer = { let state = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner); state.offer.is_none() && !state.slots.iter().any(|slot| slot.phase.load(Ordering::Acquire) == PENDING) && state.slots.len() < 257 };
            if can_offer {
                match self.request("GET", "/v1/offer", 128 * 1024) {
                    Ok((200, body)) => {
                    set_capacity_waiting(false);
                    match NativeGenerationOffer::parse(&body).and_then(|offer| { offer.validate_native_paths()?; Ok(offer) }) {
                        Ok(offer) => {
                            let slot = std::sync::Arc::new(LeaseSlot { id: offer.offer_id.clone(), profile: offer.profile.clone(), modules: offer.modules.clone(), healthy: self.healthy.clone(), phase: std::sync::atomic::AtomicU8::new(PENDING), accept: std::sync::atomic::AtomicBool::new(false), released: std::sync::atomic::AtomicBool::new(false), waker: std::sync::Mutex::new(None) });
                            let lease = std::sync::Arc::new(NativeModelLease { slot: slot.clone() });
                            let mut state = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner); state.slots.push(slot); state.offer = Some(HeldNativeOffer { offer, lease }); drop(state);
                            crate::wake_host();
                        }
                        Err(_) => {
                            if let Some(id) = serde_json::from_slice::<serde_json::Value>(&body).ok().and_then(|value| value.get("offerId").and_then(|id| id.as_str()).filter(|id| lowercase_hex(id, 32)).map(str::to_owned)) { let _ = self.request("POST", &format!("/v1/reject/{id}"), 0); }
                        }
                    }
                    }
                    Ok((204, _)) => set_capacity_waiting(false),
                    Ok((429, body)) if is_capacity_wait(&body) => set_capacity_waiting(true),
                    _ => {}
                }
            }
            if self.authority_expired() { return; }
            if DEFERRED_POLL.load(Ordering::Acquire) { crate::wake_host(); }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    }
}

static CHANNEL: OnceLock<std::sync::Arc<Broker>> = OnceLock::new();

/// 🎟️ Installs the private broker and its bounded polling owner at process entry.
pub fn install(bytes: &[u8]) -> Result<(), &'static str> {
    let broker = std::sync::Arc::new(Broker { channel: NativeGenerationChannel::parse(bytes)?, state: std::sync::Mutex::new(BrokerState { offer: None, slots: Vec::new() }), healthy: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)), last_contact: std::sync::Mutex::new(std::time::Instant::now()) });
    CHANNEL.set(broker.clone()).map_err(|_| "native generation channel already installed")?;
    std::thread::Builder::new().name("native-generation".into()).spawn(move || broker.run()).map_err(|_| "native generation channel worker unavailable")?;
    Ok(())
}

/// ⏳️ Keeps the renderer awake at the broker cadence while an owner blocks a pending generation.
pub fn set_deferred_poll(pending: bool) { DEFERRED_POLL.store(pending, std::sync::atomic::Ordering::Release); }

/// 🔌️ Whether the launcher supplied a private generation channel.
pub fn enabled() -> bool { CHANNEL.get().is_some() }

/// 🩺️ Whether the broker still has a confirmed live authority.
pub fn healthy() -> bool { CHANNEL.get().is_none_or(|broker| broker.healthy.load(std::sync::atomic::Ordering::Acquire)) }

/// 📬️ Takes one offered generation without blocking the renderer.
pub fn take_offer() -> Option<HeldNativeOffer> {
    let broker = CHANNEL.get()?;
    if !broker.healthy.load(std::sync::atomic::Ordering::Acquire) { return None; }
    broker.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).offer.take()
}

/// ↩️ Returns an unconsumed offer when interaction scheduling is temporarily full.
pub fn return_offer(offer: HeldNativeOffer) -> Result<(), HeldNativeOffer> {
    let Some(broker) = CHANNEL.get() else { return Err(offer); };
    if !broker.healthy.load(std::sync::atomic::Ordering::Acquire) { return Err(offer); }
    let mut state = broker.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if state.offer.is_some() { return Err(offer); }
    state.offer = Some(offer);
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn capacity_wait_matches_portable_cases() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../⌨️native-entrypoint/📦️modules/🎫️generation/🧪️tests/🔣️.json")).unwrap();
        for case in fixture["wait"].as_array().unwrap() {
            let bytes = serde_json::to_vec(&case["value"]).unwrap();
            assert_eq!(super::is_capacity_wait(&bytes), case["accepted"].as_bool().unwrap());
        }
        assert!(!super::is_capacity_wait(&vec![b' '; 513]));
    }

    #[test]
    fn offer_matches_portable_cases() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../⌨️native-entrypoint/📦️modules/🧪️tests/🔐️generation-channel/📜️offers.json")).unwrap();
        for case in cases {
            let bytes = serde_json::to_vec(&case["value"]).unwrap();
            assert_eq!(super::NativeGenerationOffer::parse(&bytes).is_ok(), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn offer_rejects_duplicate_members_and_relative_roots() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../⌨️native-entrypoint/📦️modules/🧪️tests/🔐️generation-channel/📜️offers.json")).unwrap();
        let mut offer = cases[0]["value"].clone();
        let duplicate = offer["modules"][0].clone();
        offer["modules"].as_array_mut().unwrap().push(duplicate);
        assert!(super::NativeGenerationOffer::parse(&serde_json::to_vec(&offer).unwrap()).is_err());
        offer["modules"].as_array_mut().unwrap().pop();
        offer["modules"][0]["root"] = serde_json::Value::String("relative/model".into());
        let parsed = super::NativeGenerationOffer::parse(&serde_json::to_vec(&offer).unwrap()).unwrap();
        assert!(parsed.validate_native_paths().is_err());
        offer["modules"][0]["root"] = serde_json::Value::String(std::env::temp_dir().to_string_lossy().into_owned());
        assert!(super::NativeGenerationOffer::parse(&serde_json::to_vec(&offer).unwrap()).unwrap().validate_native_paths().is_ok());
    }

    #[test]
    fn broker_uses_bounded_authenticated_loopback_request() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") { let mut byte = [0]; stream.read_exact(&mut byte).unwrap(); request.push(byte[0]); assert!(request.len() < 8192); }
            assert!(request.starts_with(b"GET /v1/offer HTTP/1.1\r\n"));
            assert!(request.windows(b"Authorization: Bearer ".len()).any(|part| part == b"Authorization: Bearer "));
            stream.write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n").unwrap();
        });
        let broker = super::Broker { channel: super::NativeGenerationChannel { port, capability: [b'a'; 64] }, state: std::sync::Mutex::new(super::BrokerState { offer: None, slots: Vec::new() }), healthy: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)), last_contact: std::sync::Mutex::new(std::time::Instant::now()) };
        assert_eq!(broker.request("GET", "/v1/offer", 128 * 1024).unwrap().0, 204);
        server.join().unwrap();
    }

    #[test]
    fn lease_binds_members_and_releases_only_after_last_clone() {
        use std::sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU8, Ordering}};
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../⌨️native-entrypoint/📦️modules/🧪️tests/🔐️generation-channel/📜️offers.json")).unwrap();
        let offer = super::NativeGenerationOffer::parse(&serde_json::to_vec(&cases[0]["value"]).unwrap()).unwrap();
        let module = &offer.modules[0];
        let slot = Arc::new(super::LeaseSlot { id: offer.offer_id.clone(), profile: offer.profile.clone(), modules: offer.modules.clone(), healthy: Arc::new(AtomicBool::new(true)), phase: AtomicU8::new(super::PENDING), accept: AtomicBool::new(false), released: AtomicBool::new(false), waker: Mutex::new(None) });
        let lease = Arc::new(super::NativeModelLease { slot: slot.clone() });
        assert!(lease.authorizes(&module.plugin_id, &module.package_id, &module.wasm_sha256, &module.semantic_descriptor_sha256, std::path::Path::new(&module.root), &offer.profile, &module.consumes));
        assert!(!lease.authorizes(&module.plugin_id, &module.package_id, &"0".repeat(64), &module.semantic_descriptor_sha256, std::path::Path::new(&module.root), &offer.profile, &module.consumes));
        slot.phase.store(super::ACCEPTED, Ordering::Release);
        let component = std::path::Path::new(&module.root).join("📦️component.wasm");
        let digest = [0xaa; 32];
        assert!(lease.is_active_for(&module.plugin_id, &component, &digest));
        assert!(lease.is_active_identity(&module.plugin_id, &module.package_id, &component, &module.wasm_sha256));
        assert!(!lease.is_active_identity(&module.plugin_id, "semio:other", &component, &module.wasm_sha256));
        assert_eq!(lease.active_source(&module.plugin_id), Some((component.clone(), digest)));
        assert!(lease.active_source("not-in-offer").is_none());
        slot.healthy.store(false, Ordering::Release);
        assert!(lease.active_source(&module.plugin_id).is_none());
        assert!(!lease.is_active_for(&module.plugin_id, &component, &digest));
        assert!(!lease.is_usable_for(&module.plugin_id, &component, &digest));
        let clone = lease.clone(); drop(lease); assert!(!slot.released.load(Ordering::Acquire)); drop(clone); assert!(slot.released.load(Ordering::Acquire));
    }

    #[test]
    fn protected_bootstrap_matches_portable_cases() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../🌎️hub/🔐️auth/📤️credential-delivery/🔣️native-protected-bootstrap-test.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let bytes = serde_json::to_vec(&case["value"]).unwrap();
            let valid = semio_os_kernel::os_directory::client::decode_native_protected_bootstrap(&bytes, "native").ok().is_some_and(|(_, generation)| super::NativeGenerationChannel::parse(&generation.bytes).is_ok());
            assert_eq!(valid, case["accepted"].as_bool().unwrap(), "{}", case["id"]);
        }
    }

    #[test]
    fn bootstrap_matches_portable_cases() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../⌨️native-entrypoint/📦️modules/🧪️tests/🔐️generation-channel/🔣️.json")).unwrap();
        for case in cases {
            let bytes = serde_json::to_vec(&case["value"]).unwrap();
            assert_eq!(super::NativeGenerationChannel::parse(&bytes).is_ok(), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        }
        assert!(super::NativeGenerationChannel::parse(&vec![b' '; 513]).is_err());
    }
}
