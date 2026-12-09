//! 🔐️ The sealed fleet transport of `🔐️sealed/🟦️.ts` in Rust, without external libraries: every request travels as `POST /v1/fleet/sealed` and nothing of the real request (method, path, credentials, body) is visible; a one-time X25519 key on each side, HKDF-SHA256 and AES-256-GCM make the request and its reply readable only by the holder of the server's identity key.
//!
//! The wire format is fixed by `🧬️schema/🔣️.json` and proven by the vectors of `🧪️tests/🧫️fixtures/🔣️.json` (made with `node:crypto`).
//! Plug in (client): `exchange_public(&origin_public)` → `seal_request(..)` → POST `ROUTE` with `Outgoing::headers`/`body` → `Outgoing::open(reply_header, reply_body)`.
//! Plug in (server): `exchange_private_from_seed(..)` → `open_request(..)` → `Incoming::seal(..)`; the replay table of `Incoming::replay` stays with the caller.
//!
//! @see ../🟦️.ts

#[path = "🛡️gcm/🦀️.rs"]
pub mod gcm;
#[path = "🧬️kdf/🦀️.rs"]
pub mod kdf;
#[path = "🎲️random/🦀️.rs"]
pub mod random;
#[path = "🔑️x25519/🦀️.rs"]
pub mod x25519;

use semio_framework_repo_fleet_identity::primitives::{base64url, sha256, unbase64url};

/// 🔐️ The route every sealed exchange is posted to.
pub const ROUTE: &str = "/v1/fleet/sealed";
/// 🏷️ The header of a sealed request (`1.<epk>.<timestamp>.<nonce>`).
pub const REQUEST_HEADER: &str = "x-semio-sealed";
/// 🏷️ The header of a sealed reply (`1.<epk>`).
pub const REPLY_HEADER: &str = "x-semio-sealed-reply";
/// 🕰️ The most the clock of the asker may differ from the clock of the server, in milliseconds.
pub const SKEW_MILLISECONDS: u64 = 60000;

const REQUEST_INFO: &str = "semio-fleet-sealed/1 request";
const REPLY_INFO: &str = "semio-fleet-sealed/1 reply";
const AAD_LABEL: &str = "semio-fleet-sealed/1";

/// 🚫️ Why a sealed message was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal { Malformed, Clock, Decrypt }

/// 📜️ The real request inside a sealed exchange; header names are lowercase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request { pub method: String, pub target: String, pub headers: Vec<(String, String)>, pub body: Vec<u8> }

/// 📜️ The real reply inside a sealed exchange.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply { pub status: u16, pub headers: Vec<(String, String)>, pub body: Vec<u8> }

/// 🔑️ The X25519 public key of an origin public key (SPKI DER, base64url, as the fleet registers it).
pub fn exchange_public(origin_public: &str) -> Result<[u8; 32], Refusal> {
    let der = unbase64url(origin_public).ok_or(Refusal::Malformed)?;
    let raw: [u8; 32] = der.strip_prefix(&[0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00][..]).and_then(|rest| rest.try_into().ok()).ok_or(Refusal::Malformed)?;
    x25519::from_ed25519_public(&raw).ok_or(Refusal::Malformed)
}

/// 🗝️ The X25519 private scalar of an origin private key (PKCS8 DER, base64url).
pub fn exchange_private(origin_private: &str) -> Result<[u8; 32], Refusal> {
    let der = unbase64url(origin_private.trim()).ok_or(Refusal::Malformed)?;
    let seed: [u8; 32] = der.strip_prefix(&[0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20][..]).and_then(|rest| rest.try_into().ok()).ok_or(Refusal::Malformed)?;
    Ok(x25519::from_ed25519_seed(&seed))
}

fn escape(text: &str, out: &mut String) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if (control as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", control as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
}

fn headers_json(headers: &[(String, String)]) -> String {
    let mut out = String::from("{");
    for (index, (name, value)) in headers.iter().enumerate() {
        if index > 0 { out.push(','); }
        escape(name, &mut out);
        out.push(':');
        escape(value, &mut out);
    }
    out.push('}');
    out
}

fn frame(head: &str, body: &[u8]) -> Vec<u8> {
    let mut out = (head.len() as u32).to_be_bytes().to_vec();
    out.extend_from_slice(head.as_bytes());
    out.extend_from_slice(body);
    out
}

struct Reader<'a> { text: &'a [u8], at: usize }

enum Json { Text(String), Number(f64), Object(Vec<(String, Json)>) }

impl Reader<'_> {
    fn skip(&mut self) { while self.text.get(self.at).is_some_and(u8::is_ascii_whitespace) { self.at += 1; } }
    fn eat(&mut self, byte: u8) -> Option<()> { self.skip(); (self.text.get(self.at) == Some(&byte)).then(|| self.at += 1) }
    fn hex4(&mut self) -> Option<u32> {
        let digits = std::str::from_utf8(self.text.get(self.at..self.at + 4)?).ok()?;
        self.at += 4;
        u32::from_str_radix(digits, 16).ok()
    }
    fn string(&mut self) -> Option<String> {
        self.eat(b'"')?;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let byte = *self.text.get(self.at)?;
            self.at += 1;
            match byte {
                b'"' => return String::from_utf8(out).ok(),
                b'\\' => {
                    let escape = *self.text.get(self.at)?;
                    self.at += 1;
                    let character = match escape {
                        b'"' => '"', b'\\' => '\\', b'/' => '/', b'b' => '\u{8}', b'f' => '\u{c}', b'n' => '\n', b'r' => '\r', b't' => '\t',
                        b'u' => {
                            let high = self.hex4()?;
                            if (0xd800..0xdc00).contains(&high) {
                                if self.text.get(self.at..self.at + 2)? != b"\\u" { return None; }
                                self.at += 2;
                                let low = self.hex4()?;
                                char::from_u32(0x10000 + ((high - 0xd800) << 10) + low.checked_sub(0xdc00)?)?
                            } else { char::from_u32(high)? }
                        }
                        _ => return None,
                    };
                    out.extend_from_slice(character.encode_utf8(&mut [0u8; 4]).as_bytes());
                }
                other => out.push(other),
            }
        }
    }
    fn value(&mut self) -> Option<Json> {
        self.skip();
        match *self.text.get(self.at)? {
            b'"' => self.string().map(Json::Text),
            b'{' => {
                self.at += 1;
                let mut fields = Vec::new();
                if self.eat(b'}').is_some() { return Some(Json::Object(fields)); }
                loop {
                    let key = self.string()?;
                    self.eat(b':')?;
                    fields.push((key, self.value()?));
                    if self.eat(b',').is_none() { self.eat(b'}')?; return Some(Json::Object(fields)); }
                }
            }
            _ => {
                let start = self.at;
                while self.text.get(self.at).is_some_and(|byte| byte.is_ascii_digit() || matches!(byte, b'-' | b'+' | b'.' | b'e' | b'E')) { self.at += 1; }
                std::str::from_utf8(&self.text[start..self.at]).ok()?.parse().ok().map(Json::Number)
            }
        }
    }
}

fn parse_head(bytes: &[u8]) -> Option<Vec<(String, Json)>> {
    let mut reader = Reader { text: bytes, at: 0 };
    let Json::Object(fields) = reader.value()? else { return None };
    reader.skip();
    (reader.at == bytes.len()).then_some(fields)
}

fn header_map(value: Json) -> Option<Vec<(String, String)>> {
    let Json::Object(fields) = value else { return None };
    let valid_name = |name: &str| name.len() <= 64 && name.bytes().enumerate().all(|(index, byte)| byte.is_ascii_lowercase() || byte.is_ascii_digit() || (index > 0 && byte == b'-'));
    (fields.len() <= 32).then_some(())?;
    fields.into_iter().map(|(name, value)| match value { Json::Text(text) if valid_name(&name) && text.chars().count() <= 2048 => Some((name, text)), _ => None }).collect()
}

type Head = Vec<(String, Json)>;

fn unframe(plain: &[u8]) -> Result<(Head, &[u8]), Refusal> {
    let length = u32::from_be_bytes(plain.get(..4).ok_or(Refusal::Malformed)?.try_into().map_err(|_| Refusal::Malformed)?) as usize;
    if length > 65536 || 4 + length > plain.len() { return Err(Refusal::Malformed); }
    Ok((parse_head(&plain[4..4 + length]).ok_or(Refusal::Malformed)?, &plain[4 + length..]))
}

fn field(fields: &mut Vec<(String, Json)>, name: &str) -> Option<Json> { fields.iter().position(|(key, _)| key == name).map(|index| fields.remove(index).1) }

fn request_of(plain: &[u8]) -> Result<Request, Refusal> {
    let (mut fields, body) = unframe(plain)?;
    let (Some(Json::Text(method)), Some(Json::Text(target)), Some(headers)) = (field(&mut fields, "method"), field(&mut fields, "target"), field(&mut fields, "headers")) else { return Err(Refusal::Malformed) };
    let target_ok = target.starts_with('/') && target.chars().count() <= 2048 && !target.chars().any(char::is_whitespace);
    if !fields.is_empty() || !["GET", "HEAD", "POST", "PUT", "DELETE"].contains(&method.as_str()) || !target_ok { return Err(Refusal::Malformed); }
    Ok(Request { method, target, headers: header_map(headers).ok_or(Refusal::Malformed)?, body: body.to_vec() })
}

fn reply_of(plain: &[u8]) -> Result<Reply, Refusal> {
    let (mut fields, body) = unframe(plain)?;
    let (Some(Json::Number(status)), Some(headers)) = (field(&mut fields, "status"), field(&mut fields, "headers")) else { return Err(Refusal::Malformed) };
    if !fields.is_empty() || status.fract() != 0.0 || !(100.0..=599.0).contains(&status) { return Err(Refusal::Malformed); }
    Ok(Reply { status: status as u16, headers: header_map(headers).ok_or(Refusal::Malformed)?, body: body.to_vec() })
}

fn key32(text: &str) -> Option<[u8; 32]> { if text.len() == 43 { unbase64url(text)?.try_into().ok() } else { None } }

fn derive(secret: &[u8], salt: &[u8], label: &str, group: &str) -> ([u8; 32], [u8; 12]) {
    let mut info = label.as_bytes().to_vec();
    info.push(0);
    info.extend_from_slice(group.as_bytes());
    let material = kdf::hkdf_sha256(secret, salt, &info, 44);
    (material[..32].try_into().unwrap_or([0; 32]), material[32..].try_into().unwrap_or([0; 12]))
}

fn aad(label: &str, group: &str, extra: &[u8]) -> Vec<u8> {
    let mut out = label.as_bytes().to_vec();
    out.push(0);
    out.extend_from_slice(group.as_bytes());
    out.push(0);
    out.extend_from_slice(extra);
    out
}

fn stamped(timestamp: u64, nonce: &[u8]) -> Vec<u8> {
    let mut out = timestamp.to_be_bytes().to_vec();
    out.extend_from_slice(nonce);
    out
}

fn valid_group(group: &str) -> bool { group.len() <= 16 && group.bytes().enumerate().all(|(index, byte)| byte.is_ascii_lowercase() || (index > 0 && byte.is_ascii_digit())) && !group.is_empty() }

/// 📦️ A request sealed for one server; `open` reads its reply.
#[derive(Debug)]
pub struct Outgoing { pub header: String, pub body: Vec<u8>, ephemeral: [u8; 32], epk: [u8; 32], first: [u8; 32], group: String, hash: [u8; 32] }

impl Outgoing {
    /// 🔓️ Opens the reply of the server (`x-semio-sealed-reply` and the body of its 200).
    pub fn open(&self, reply_header: Option<&str>, body: &[u8]) -> Result<Reply, Refusal> {
        let encoded = reply_header.and_then(|text| text.strip_prefix("1.")).ok_or(Refusal::Malformed)?;
        let server_epk = key32(encoded).ok_or(Refusal::Malformed)?;
        let second = x25519::scalar_mult(&self.ephemeral, &server_epk);
        let secret = [self.first, second].concat();
        let salt = [self.epk.as_slice(), &server_epk, &self.hash].concat();
        let (key, iv) = derive(&secret, &salt, REPLY_INFO, &self.group);
        let plain = gcm::open(&key, &iv, &aad(&format!("{AAD_LABEL} reply"), &self.group, &self.hash), body).ok_or(Refusal::Decrypt)?;
        reply_of(&plain)
    }
}

/// 🔏️ Seals a request for the server with the X25519 key `server_public` of group `group`; `seeds` (tests, vectors) replaces the random one-time key and nonce.
pub fn seal_request(server_public: &[u8; 32], group: &str, request: &Request, now: u64, seeds: Option<([u8; 32], [u8; 16])>) -> Result<Outgoing, Refusal> {
    let method_ok = ["GET", "HEAD", "POST", "PUT", "DELETE"].contains(&request.method.as_str());
    if !valid_group(group) || !method_ok || !request.target.starts_with('/') { return Err(Refusal::Malformed); }
    let (ephemeral, nonce) = match seeds {
        Some(seeds) => seeds,
        None => {
            let (mut key, mut nonce) = ([0u8; 32], [0u8; 16]);
            random::fill(&mut key).and_then(|()| random::fill(&mut nonce)).ok_or(Refusal::Malformed)?;
            (key, nonce)
        }
    };
    let epk = x25519::public_key(&ephemeral);
    let first = x25519::scalar_mult(&ephemeral, server_public);
    let (key, iv) = derive(&first, &[epk.as_slice(), server_public].concat(), REQUEST_INFO, group);
    let mut head = String::from("{\"method\":");
    escape(&request.method, &mut head);
    head.push_str(",\"target\":");
    escape(&request.target, &mut head);
    head.push_str(&format!(",\"headers\":{}}}", headers_json(&request.headers)));
    let body = gcm::seal(&key, &iv, &aad(AAD_LABEL, group, &stamped(now, &nonce)), &frame(&head, &request.body));
    let header = format!("1.{}.{now}.{}", base64url(&epk), base64url(&nonce));
    Ok(Outgoing { header, hash: sha256(&body), body, ephemeral, epk, first, group: group.to_owned() })
}

/// 📥️ A request opened by the server.
#[derive(Debug)]
pub struct Incoming { pub request: Request, pub replay: String, group: String, epk: [u8; 32], first: [u8; 32], hash: [u8; 32] }

impl Incoming {
    /// 🔏️ Seals the reply with a one-time key of the server; returns the `x-semio-sealed-reply` value and the body. `seed` replaces the random key (tests, vectors).
    pub fn seal(&self, reply: &Reply, seed: Option<[u8; 32]>) -> Result<(String, Vec<u8>), Refusal> {
        let ephemeral = match seed { Some(seed) => seed, None => { let mut key = [0u8; 32]; random::fill(&mut key).ok_or(Refusal::Malformed)?; key } };
        let server_epk = x25519::public_key(&ephemeral);
        let second = x25519::scalar_mult(&ephemeral, &self.epk);
        let (key, iv) = derive(&[self.first, second].concat(), &[self.epk.as_slice(), &server_epk, &self.hash].concat(), REPLY_INFO, &self.group);
        let head = format!("{{\"status\":{},\"headers\":{}}}", reply.status, headers_json(&reply.headers));
        Ok((format!("1.{}", base64url(&server_epk)), gcm::seal(&key, &iv, &aad(&format!("{AAD_LABEL} reply"), &self.group, &self.hash), &frame(&head, &reply.body))))
    }
}

/// 🔓️ Opens a sealed request with the private exchange key of the server of group `group`: refuses a message outside the clock skew, one that is not the wire format and one that does not authenticate.
pub fn open_request(server_private: &[u8; 32], group: &str, header: Option<&str>, body: &[u8], now: u64, skew_milliseconds: u64) -> Result<Incoming, Refusal> {
    let parts: Vec<&str> = header.ok_or(Refusal::Malformed)?.split('.').collect();
    let [version, encoded_key, stamp, encoded_nonce] = parts[..] else { return Err(Refusal::Malformed) };
    let nonce = if encoded_nonce.len() == 22 { unbase64url(encoded_nonce).ok_or(Refusal::Malformed)? } else { return Err(Refusal::Malformed) };
    let epk = key32(encoded_key).ok_or(Refusal::Malformed)?;
    if version != "1" || stamp.is_empty() || stamp.len() > 15 || !stamp.bytes().all(|byte| byte.is_ascii_digit()) || !valid_group(group) { return Err(Refusal::Malformed); }
    let timestamp: u64 = stamp.parse().map_err(|_| Refusal::Malformed)?;
    if now.abs_diff(timestamp) > skew_milliseconds { return Err(Refusal::Clock); }
    let server_public = x25519::public_key(server_private);
    let first = x25519::scalar_mult(server_private, &epk);
    let (key, iv) = derive(&first, &[epk.as_slice(), &server_public].concat(), REQUEST_INFO, group);
    let plain = gcm::open(&key, &iv, &aad(AAD_LABEL, group, &stamped(timestamp, &nonce)), body).ok_or(Refusal::Decrypt)?;
    Ok(Incoming { request: request_of(&plain)?, replay: format!("{encoded_key}.{encoded_nonce}"), group: group.to_owned(), epk, first, hash: sha256(body) })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
