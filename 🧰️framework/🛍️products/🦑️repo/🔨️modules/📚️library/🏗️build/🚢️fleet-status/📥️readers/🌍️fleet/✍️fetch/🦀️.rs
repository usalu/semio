//! ✍️ The signed `GET` of the fleet: the credential follows the URL (the machine's role key for a URL the fleet facts name, the operator token for an explicit endpoint, nothing otherwise), a cache endpoint of a sealed fleet is asked inside the sealed envelope, and a 401 that carries the clock of the server is repeated once with the corrected clock.
//!
//! @see ../../../../🌐️remote-cache/🛰️fleet/🟦️.ts `remoteCacheFetchV1`, `sealedSignedV1`, ../../../../🌐️remote-cache/🔐️sealed/🟦️.ts `createSealedFetchV1`, ../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts `fleetSignedFetchV1`

use super::Context;
use super::resolve::{self, Cache, Named};
use semio_framework_repo_fleet_http::{get_via, post_via, tls, Failure, Request, Response};
use semio_framework_repo_fleet_identity::registration;
use semio_framework_repo_fleet_sealed as sealed;
use semio_framework_repo_fleet_tls::Trust;
use semio_framework_repo_fleet_identity::signer::{nonce, target_of, Audience, Signer, SKEW_MILLISECONDS, TIME_HEADER};
use std::sync::Mutex;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// 🪝️ What one run needs to ask the fleet: the credentials, the names the fleet facts know and the bounds.
pub struct Fetcher<'a> {
    pub ctx: &'a Context,
    pub named: Named,
    pub token: Option<String>,
    pub explicit: Option<String>,
    pub directory: PathBuf,
    pub timeout: Duration,
    pub trust: Trust,
    signers: Mutex<BTreeMap<String, Option<Signer>>>,
    server: Mutex<Option<(String, Instant)>>,
    skew: Mutex<i64>,
}

const KEY_SECONDS: u64 = 60;
const DROPPED: [&str; 12] = ["host", "connection", "content-length", "transfer-encoding", "keep-alive", "upgrade", "accept-encoding", "te", "trailer", "proxy-authorization", sealed::REQUEST_HEADER, sealed::REPLY_HEADER];

fn kept(headers: &[(String, String)]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (name, value) in headers {
        let name = name.to_ascii_lowercase();
        let shaped = (1..=64).contains(&name.len()) && name.bytes().enumerate().all(|(at, byte)| byte.is_ascii_lowercase() || byte.is_ascii_digit() || (at > 0 && byte == b'-'));
        if DROPPED.contains(&name.as_str()) || !shaped || value.encode_utf16().count() > 2048 { continue; }
        match out.iter().position(|(key, _)| *key == name) { Some(at) => out[at].1 = value.clone(), None if out.len() < 32 => out.push((name, value.clone())), None => {} }
    }
    out
}

fn now() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64) }

impl<'a> Fetcher<'a> {
    pub fn new(ctx: &'a Context, named: Named, cache: Option<&Cache>) -> Fetcher<'a> {
        let env = |variable: &str| ctx.env(variable);
        Fetcher {
            ctx, named, token: cache.and_then(|cache| cache.token.clone()), explicit: cache.and_then(|cache| cache.explicit.clone()),
            directory: machine_state::path(&ctx.root, [".cache", "f", "identity"], &env), timeout: Duration::from_millis(3000), trust: Trust::default(), signers: Mutex::new(BTreeMap::new()), server: Mutex::new(None), skew: Mutex::new(0),
        }
    }

    fn signer(&self, role: &str) -> bool {
        let mut signers = self.signers.lock().expect("signers");
        signers.entry(role.to_owned()).or_insert_with(|| Signer::load(&self.directory, role)).is_some()
    }

    fn send(&self, url: &str, role: &str, audience: Audience, extra: &[(String, String)], maximum: usize, retry: bool) -> Result<Response, Failure> {
        let named = resolve::names(&self.named, url);
        let sealed = named && self.named.sealed && self.signer("cache-read") && self.named.candidates.iter().any(|endpoint| resolve::origin(endpoint) == resolve::origin(url));
        let mut headers: Vec<(String, String)> = extra.to_vec();
        let signed = named && self.signer("cache-read") && self.signer(role);
        if signed {
            let signers = self.signers.lock().expect("signers");
            let signer = signers[role].as_ref().expect("signer");
            for (name, value) in signer.sign(audience, "GET", &target_of(url), None, now(), &nonce()) { headers.retain(|(key, _)| !key.eq_ignore_ascii_case(&name)); headers.push((name, value)); }
        } else if let Some(token) = self.token.as_ref().filter(|_| named || self.explicit.as_ref().is_some_and(|explicit| resolve::origin(url) == resolve::origin(explicit))) {
            headers.retain(|(key, _)| !key.eq_ignore_ascii_case("authorization"));
            headers.push(("authorization".to_owned(), format!("Bearer {token}")));
        }
        let deadline = Instant::now() + self.timeout.min(self.ctx.remaining());
        let cancelled = || self.ctx.cancelled();
        if sealed { return self.sealed(url, &headers, deadline, maximum); }
        let response = get_via(&Request { url, headers: &headers, deadline, cancelled: &cancelled, maximum_bytes: maximum }, tls::system(), &self.trust)?;
        if response.status == 401 && retry && signed {
            let server = response.header(TIME_HEADER).and_then(|value| value.parse::<f64>().ok()).filter(|value| value.is_finite() && *value > 0.0);
            let mut signers = self.signers.lock().expect("signers");
            if let (Some(server), Some(Some(signer))) = (server, signers.get_mut(role)) {
                if ((server as i64) - (now() + signer.offset)).abs() > SKEW_MILLISECONDS { signer.offset = server as i64 - now(); drop(signers); return self.send(url, role, audience, extra, maximum, false); }
            }
        }
        Ok(response)
    }

    fn server_key(&self) -> Option<String> {
        let mut held = self.server.lock().expect("server key");
        if let Some((key, at)) = held.as_ref().filter(|(_, at)| at.elapsed() < Duration::from_secs(KEY_SECONDS)) { let _ = at; return Some(key.clone()); }
        let store = self.ctx.store().ok().flatten()?;
        let key = registration::read_origin_key(&[store.as_path()], &format!("{}-server", self.named.group))?;
        *held = Some((key.clone(), Instant::now()));
        Some(key)
    }

    fn refusal(status: u16, reason: &str) -> Response { Response { status, headers: vec![("x-semio-sealed-error".to_owned(), reason.to_owned())], body: Vec::new() } }

    /// 🔏️ Asks a cache endpoint of a sealed fleet inside the sealed envelope: the signed request is sealed for the server of the group, posted to the sealed route and its reply opened; a 401 with the clock of the server is repeated once with the corrected clock.
    fn sealed(&self, url: &str, headers: &[(String, String)], deadline: Instant, maximum: usize) -> Result<Response, Failure> {
        let Some(public) = self.server_key().and_then(|key| sealed::exchange_public(&key).ok()) else { return Ok(Self::refusal(503, "server-key-unknown")) };
        let request = sealed::Request { method: "GET".to_owned(), target: target_of(url), headers: kept(headers), body: Vec::new() };
        let route = format!("{}{}", resolve::origin(url), sealed::ROUTE);
        let cancelled = || self.ctx.cancelled();
        for retry in [true, false] {
            let offset = *self.skew.lock().expect("skew");
            let outgoing = sealed::seal_request(&public, &self.named.group, &request, (now() + offset).max(0) as u64, None).map_err(|_| Failure::Unavailable("sealed request".to_owned()))?;
            let wire = [(sealed::REQUEST_HEADER.to_owned(), outgoing.header.clone())];
            let answer = post_via(&Request { url: &route, headers: &wire, deadline, cancelled: &cancelled, maximum_bytes: maximum + 4096 }, "application/octet-stream", &outgoing.body, tls::system(), &self.trust)?;
            if answer.status == 401 {
                let server = answer.header(TIME_HEADER).and_then(|value| value.parse::<f64>().ok()).filter(|value| value.is_finite() && *value > 0.0);
                match server {
                    Some(server) if retry && (server - (now() + offset) as f64).abs() > SKEW_MILLISECONDS as f64 / 4.0 => { *self.skew.lock().expect("skew") = server as i64 - now(); continue; }
                    _ => return Ok(Response { status: 401, headers: Vec::new(), body: b"Unauthorized\n".to_vec() }),
                }
            }
            if answer.status != 200 { return Ok(Self::refusal(if matches!(answer.status, 404 | 413 | 503) { answer.status } else { 502 }, "refused")); }
            return match outgoing.open(answer.header(sealed::REPLY_HEADER), &answer.body) {
                Ok(reply) if reply.body.len() > maximum => Err(Failure::TooLarge),
                Ok(reply) => Ok(Response { status: reply.status, headers: reply.headers.into_iter().map(|(name, value)| (name.to_ascii_lowercase(), value)).collect(), body: reply.body }),
                Err(_) => Ok(Self::refusal(502, "reply-refused")),
            };
        }
        Ok(Self::refusal(502, "refused"))
    }

    /// 📡️ Asks for a URL as a role of this machine for an audience.
    pub fn get(&self, url: &str, role: &str, audience: Audience, extra: &[(String, String)], maximum: usize) -> Result<Response, Failure> { self.send(url, role, audience, extra, maximum, true) }

    /// 🔒️ Asks for an execution observation only when the configured identity can authenticate.
    pub fn execution_observation(&self, url: &str, maximum: usize) -> Result<Response, Failure> {
        let named = resolve::names(&self.named, url);
        let signed = named && self.signer("cache-read") && self.signer("submit");
        let bearer = self.token.is_some() && (named || self.explicit.as_ref().is_some_and(|explicit| resolve::origin(url) == resolve::origin(explicit)));
        if !signed && !bearer {
            return Err(Failure::Unavailable("scheduler credentials unavailable".to_owned()));
        }
        self.get(url, "submit", Audience::Execution, &[], maximum)
    }
}
