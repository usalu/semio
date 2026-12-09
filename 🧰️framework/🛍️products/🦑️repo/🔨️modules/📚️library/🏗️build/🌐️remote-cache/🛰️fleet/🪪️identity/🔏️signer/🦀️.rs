//! 🔏️ The signer of one role of this machine: its key, the string a request signs and the headers that carry the signature.
//!
//! @see ../🟦️.ts `loadFleetSignerV1`, `fleetSignedFetchV1`

use super::primitives::{base64url, ed25519, hex, sha256, unbase64url};
use std::path::Path;

const SCHEME: &str = "Semio-Fleet";
const PREFIX: &str = "semio-fleet-v1";

/// 🏷️ The header that carries the hash of the request body, `-` when it is not bound.
pub const CONTENT_HEADER: &str = "x-semio-content-sha256";

/// 🕰️ The response header with the clock of the server.
pub const TIME_HEADER: &str = "x-semio-time";

/// 🕰️ The difference to the server clock below which a clock is not corrected: a quarter of the skew the server accepts.
pub const SKEW_MILLISECONDS: i64 = 60_000 / 4;

/// 🎯️ The service a signature is made for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Audience { Cache, Execution }

impl Audience { pub fn name(self) -> &'static str { match self { Audience::Cache => "cache", Audience::Execution => "execution" } } }

/// 🔏️ One role of one origin, ready to sign; `offset` is the learned difference to the server clock.
pub struct Signer { pub origin: String, pub role: String, seed: [u8; 32], pub offset: i64 }

/// 🧮️ The SHA-256 of bytes as hex, the value of the content header.
pub fn content_hash(data: &[u8]) -> String { hex(&sha256(data)) }

/// 📜️ The text a request signs.
pub fn string_to_sign(audience: Audience, origin: &str, role: &str, timestamp: i64, nonce: &str, method: &str, target: &str, content: &str) -> String {
    [PREFIX, audience.name(), origin, role, &timestamp.to_string(), nonce, &method.to_uppercase(), target, content].join("\n")
}

pub fn valid_origin(text: &str) -> bool {
    let mut characters = text.chars();
    text.len() <= 64 && characters.next().is_some_and(|first| first.is_ascii_alphanumeric()) && characters.all(|next| next.is_ascii_alphanumeric() || matches!(next, '.' | '_' | '-'))
}

/// 🔑️ The seed of a PKCS#8 Ed25519 private key in base64url.
pub fn seed_of(encoded: &str) -> Option<[u8; 32]> {
    let der = unbase64url(encoded.trim())?;
    (der.len() == 48 && der[..16] == [0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20]).then(|| der[16..].try_into().ok())?
}

impl Signer {
    /// 🔑️ Loads the signer of a role from the identity directory of a machine (`registration.json` and `<role>.key`); `None` without an identity.
    pub fn load(directory: &Path, role: &str) -> Option<Signer> {
        let registration: serde_json::Value = serde_json::from_slice(&std::fs::read(directory.join("registration.json")).ok()?).ok()?;
        let origin = registration.get("originId")?.as_str().filter(|origin| valid_origin(origin))?.to_owned();
        let seed = seed_of(&std::fs::read_to_string(directory.join(format!("{role}.key"))).ok()?)?;
        Some(Signer { origin, role: role.to_owned(), seed, offset: 0 })
    }

    /// 🔑️ A signer from a seed (tests).
    pub fn from_seed(origin: &str, role: &str, seed: [u8; 32]) -> Signer { Signer { origin: origin.to_owned(), role: role.to_owned(), seed, offset: 0 } }

    /// 🔑️ The public key of the role.
    pub fn public_key(&self) -> [u8; 32] { ed25519::public_key(&self.seed) }

    /// ✍️ The `authorization` and the content header of one request.
    pub fn sign(&self, audience: Audience, method: &str, target: &str, content: Option<&str>, now: i64, nonce: &str) -> [(String, String); 2] {
        let timestamp = now + self.offset;
        let content = content.unwrap_or("-");
        let text = string_to_sign(audience, &self.origin, &self.role, timestamp, nonce, method, target, content);
        let signature = base64url(&ed25519::sign(&self.seed, text.as_bytes()));
        [
            ("authorization".to_owned(), format!("{SCHEME} o={} r={} a={} t={timestamp} n={nonce} s={signature}", self.origin, self.role, audience.name())),
            (CONTENT_HEADER.to_owned(), content.to_owned()),
        ]
    }
}

/// 🎲️ A fresh nonce of sixteen bytes in base64url; it must be unique, not secret.
pub fn nonce() -> String {
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut first = std::collections::hash_map::RandomState::new().build_hasher();
    first.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    first.write_u32(std::process::id());
    first.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_nanos()));
    let mut second = std::collections::hash_map::RandomState::new().build_hasher();
    second.write_u8(1);
    let mut seed = first.finish().to_be_bytes().to_vec();
    seed.extend_from_slice(&second.finish().to_be_bytes());
    base64url(&sha256(&seed)[..16])
}

/// 🌐️ The path and query of a URL, the part of the request that is signed.
pub fn target_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let path = rest.find(['/', '?']).map_or("/", |at| &rest[at..]);
    let path = path.split('#').next().unwrap_or("/");
    if path.starts_with('?') { format!("/{path}") } else { path.to_owned() }
}
