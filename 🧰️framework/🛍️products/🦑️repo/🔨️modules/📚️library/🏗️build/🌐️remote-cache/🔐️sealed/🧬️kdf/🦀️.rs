//! 🧬️ HMAC-SHA256 (RFC 2104) and HKDF-SHA256 (RFC 5869) on the SHA-256 of the identity primitives.
//!
//! @see https://www.rfc-editor.org/rfc/rfc5869

use semio_framework_repo_fleet_identity::primitives::sha256;

/// 🧬️ The HMAC-SHA256 of a message under a key of any length.
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut block = [0u8; 64];
    if key.len() > 64 { block[..32].copy_from_slice(&sha256(key)); } else { block[..key.len()].copy_from_slice(key); }
    let mut inner: Vec<u8> = block.iter().map(|byte| byte ^ 0x36).collect();
    inner.extend_from_slice(message);
    let mut outer: Vec<u8> = block.iter().map(|byte| byte ^ 0x5c).collect();
    outer.extend_from_slice(&sha256(&inner));
    sha256(&outer)
}

/// 🧬️ `length` bytes (at most 255 · 32) derived from `secret` with `salt` and `info`.
pub fn hkdf_sha256(secret: &[u8], salt: &[u8], info: &[u8], length: usize) -> Vec<u8> {
    let key = hmac_sha256(salt, secret);
    let mut out = Vec::with_capacity(length);
    let mut block: Vec<u8> = Vec::new();
    let mut counter = 1u8;
    while out.len() < length {
        let mut message = block.clone();
        message.extend_from_slice(info);
        message.push(counter);
        block = hmac_sha256(&key, &message).to_vec();
        out.extend_from_slice(&block);
        counter += 1;
    }
    out.truncate(length);
    out
}
