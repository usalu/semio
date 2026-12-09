//! 📇️ The registration an origin publishes in the group store (`v1/origins/<origin>/fleet-auth.json`): well formed and signed by its own origin key, whose public half is what a peer seals to.
//!
//! @see ../🟦️.ts `readFleetOriginKeyV1`, `fleetRegistrationPathV1`

use super::primitives::ed25519;
use super::primitives::{base64url, unbase64url};
use super::signer::valid_origin;
use serde_json::Value;
use std::path::Path;

const SPKI: [u8; 12] = [0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00];
const KEYS: [&str; 7] = ["version", "originId", "group", "sequence", "createdAtMs", "origin", "keys"];

/// 🔑️ The 32 bytes of a public key in SPKI (base64url).
pub fn public_of(encoded: &str) -> Option<[u8; 32]> {
    let der = unbase64url(encoded)?;
    (der.len() == 44 && der[..12] == SPKI).then(|| der[12..].try_into().ok())?
}

/// 🧮️ The canonical text a registration is signed over: keys sorted, no whitespace.
pub fn canonical(value: &Value) -> String {
    match value {
        Value::Array(items) => format!("[{}]", items.iter().map(canonical).collect::<Vec<_>>().join(",")),
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
            format!("{{{}}}", keys.iter().map(|key| format!("{}:{}", Value::String((*key).clone()), canonical(&map[*key]))).collect::<Vec<_>>().join(","))
        }
        other => other.to_string(),
    }
}

fn well_formed(registration: &Value) -> bool {
    let Some(map) = registration.as_object() else { return false };
    let text = |name: &str| map.get(name).and_then(Value::as_str);
    let count = |name: &str| map.get(name).and_then(Value::as_u64);
    map.keys().all(|key| KEYS.contains(&key.as_str()) || matches!(key.as_str(), "rotatedFrom" | "signature"))
        && KEYS.iter().chain(["signature"].iter()).all(|key| map.contains_key(*key))
        && map.get("version").and_then(Value::as_u64) == Some(1)
        && text("originId").is_some_and(valid_origin) && text("group").is_some_and(valid_origin)
        && count("sequence").is_some_and(|value| value >= 1) && count("createdAtMs").is_some()
        && text("origin").is_some_and(|key| public_of(key).is_some()) && text("signature").is_some_and(|signature| unbase64url(signature).is_some_and(|bytes| bytes.len() == 64))
        && map.get("keys").and_then(Value::as_object).is_some_and(|keys| !keys.is_empty() && keys.values().all(|key| key.as_str().is_some_and(|key| public_of(key).is_some())))
        && map.get("rotatedFrom").is_none_or(|from| from.as_object().is_some_and(|from| from.len() == 2 && from.get("publicKey").and_then(Value::as_str).is_some_and(|key| public_of(key).is_some()) && from.get("signature").and_then(Value::as_str).is_some()))
}

/// 🔎️ The origin public key (SPKI, base64url) of a registration text for an origin: well formed and signed by that very key; `None` otherwise.
pub fn origin_key_of(text: &[u8], origin_id: &str) -> Option<String> {
    let mut registration: Value = serde_json::from_slice(text).ok()?;
    if !well_formed(&registration) || registration["originId"].as_str() != Some(origin_id) { return None; }
    let origin = registration["origin"].as_str()?.to_owned();
    let signature: [u8; 64] = unbase64url(registration["signature"].as_str()?)?.try_into().ok()?;
    let map = registration.as_object_mut()?;
    map.remove("signature");
    if let Some(from) = map.get_mut("rotatedFrom").and_then(Value::as_object_mut) { from.remove("signature"); }
    ed25519::verify(&public_of(&origin)?, canonical(&registration).as_bytes(), &signature).then_some(origin)
}

/// 📍️ Where an origin publishes its registration in the group store.
pub fn path(store: &Path, origin_id: &str) -> std::path::PathBuf { store.join("v1").join("origins").join(origin_id).join("fleet-auth.json") }

/// 🔑️ The origin key that a store registers for an origin; `None` when there is none or it does not verify.
pub fn read_origin_key(stores: &[&Path], origin_id: &str) -> Option<String> {
    if !valid_origin(origin_id) { return None; }
    stores.iter().find_map(|store| origin_key_of(&std::fs::read(path(store, origin_id)).ok()?, origin_id))
}

/// 🔑️ The SPKI of a public key, as the registration carries it.
pub fn spki_of(public: &[u8; 32]) -> String { let mut der = SPKI.to_vec(); der.extend_from_slice(public); base64url(&der) }
