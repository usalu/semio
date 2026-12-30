//! 🧭️ Finds one service of one machine by its origin id: the endpoint that answered last, the addresses the machine published in the store (mirrored on this machine for when the store is away), then DNS-SD.
//!
//! @see ../../../../../🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts `resolveFleetEndpointV1`
use super::{parse, replace, within, STORE};
use semio_framework_pack_json::{self as json, Value};
use std::collections::BTreeMap;
use std::io::Read;
use std::net::{IpAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const SERVICE_TYPE: &str = "_semio-fleet._tcp";
const DISCOVERY: Duration = Duration::from_millis(1500);

/// 🆔️ Whether a word is a declared origin or group id.
pub fn is_origin(text: &str) -> bool {
    text.len() <= 64 && text.starts_with(|first: char| first.is_ascii_lowercase()) && text.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn usable(address: IpAddr) -> bool {
    !address.is_loopback() && !address.is_unspecified() && match address { IpAddr::V4(address) => !address.is_link_local(), IpAddr::V6(address) => address.segments()[0] & 0xffc0 != 0xfe80 }
}

struct Row { address: IpAddr, prefix: u32, scope: u8 }

/// 📇️ The published addresses of one machine.
pub struct Set { rows: Vec<Row>, observed: u64, ttl: u64 }

impl Set {
    fn parse(bytes: &[u8], origin: &str) -> Option<Set> {
        let value = parse(bytes)?;
        if value["version"].as_u64() != Some(1) || value["origin"].as_str() != Some(origin) || value["name"].as_str() != Some(&format!("semio-{origin}")) { return None; }
        let rows = value["addresses"].as_array()?.iter().map(|row| {
            let address: IpAddr = row["address"].as_str()?.parse().ok().filter(|address| usable(*address))?;
            let prefix = row["prefix"].as_u64().filter(|prefix| *prefix <= 128)? as u32;
            let scope = match row["scope"].as_str()? { "private" => 0, "unique-local" => 1, "global" => 2, _ => return None };
            Some(Row { address, prefix, scope })
        }).collect::<Option<Vec<_>>>()?;
        Some(Set { rows, observed: value["observedAtMs"].as_u64()?, ttl: value["ttlMs"].as_u64()? })
    }

    fn fresh(&self) -> bool { super::now_milliseconds() < self.observed.saturating_add(self.ttl) }

    /// 🧮️ The endpoints in the order a client tries them: a shared network first (when `near` is asked), then by scope, IPv4 before IPv6, ties in the published order.
    pub fn endpoints(&self, port: u16, near: bool) -> Vec<String> {
        let mut rows: Vec<(bool, u8, bool, String)> = self.rows.iter().map(|row| {
            let host = match row.address { IpAddr::V4(address) => address.to_string(), IpAddr::V6(address) => format!("[{address}]") };
            (!(near && shares_network(row, port)), row.scope, row.address.is_ipv6(), format!("http://{host}:{port}"))
        }).collect();
        rows.sort_by_key(|row| (row.0, row.1, row.2));
        let mut endpoints: Vec<String> = Vec::new();
        for row in rows { if !endpoints.contains(&row.3) { endpoints.push(row.3); } }
        endpoints
    }
}

/// 📶️ Whether the address lies in the network of the interface this machine would reach it by, read from the source address of an unsent datagram.
fn shares_network(row: &Row, port: u16) -> bool {
    let bind = if row.address.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
    let Ok(source) = UdpSocket::bind(bind).and_then(|socket| { socket.connect((row.address, port))?; socket.local_addr() }) else { return false };
    let bits = |address: IpAddr| match address { IpAddr::V4(address) => (u128::from(u32::from(address)) << 96, 32), IpAddr::V6(address) => (u128::from(address), 128) };
    let ((own, width), (peer, _)) = (bits(source.ip()), bits(row.address));
    row.prefix <= width && (row.prefix == 0 || own >> (128 - row.prefix) == peer >> (128 - row.prefix))
}

fn set_path(store: &Path, origin: &str) -> PathBuf { store.join("v1").join("origins").join(origin).join("addresses.json") }

fn mirror_path(root: &Path, origin: &str) -> PathBuf { root.join(".cache").join("f").join("addresses").join(format!("{origin}.json")) }

fn stored(store: &Path, origin: &str) -> Option<(Vec<u8>, Set)> {
    let path = set_path(store, origin);
    let bytes = within(STORE, move || std::fs::read(path))?.ok()?;
    let set = Set::parse(&bytes, origin)?;
    Some((bytes, set))
}

/// 📖️ The set the store holds.
pub fn published(store: &Path, origin: &str) -> Option<Set> { stored(store, origin).map(|(_, set)| set) }

/// 🪞️ The set this machine last read from the store.
pub fn mirrored(root: &Path, origin: &str) -> Option<Set> { Set::parse(&std::fs::read(mirror_path(root, origin)).ok()?, origin) }

fn mirror(root: &Path, store: &Path, origin: &str) -> Option<Set> {
    let (bytes, set) = stored(store, origin)?;
    let copy = mirror_path(root, origin);
    if std::fs::read(&copy).ok().as_ref() != Some(&bytes) { let _ = replace(&copy, &bytes, 0o644); }
    Some(set)
}

fn last_good_path(root: &Path) -> PathBuf { root.join(".cache").join("f").join("last-good.json") }

fn remembered(root: &Path) -> Value { std::fs::read(last_good_path(root)).ok().and_then(|bytes| parse(&bytes)).unwrap_or(Value::Null) }

/// 📌️ The endpoint that answered last for a service key.
pub fn last_good(root: &Path, key: &str) -> Option<String> { remembered(root)[key].as_str().map(str::to_owned) }

fn remember(root: &Path, key: &str, endpoint: &str) {
    let current = remembered(root);
    if current[key].as_str() == Some(endpoint) { return; }
    let mut next = current.as_object().cloned().unwrap_or_else(json::Object::new);
    next.insert(key.to_owned(), endpoint.into());
    let _ = replace(&last_good_path(root), format!("{}\n", json::to_string_pretty(&Value::Object(next))).as_bytes(), 0o644);
}

fn port_of(endpoint: &str) -> u16 {
    let authority = endpoint.split_once("://").map_or(endpoint, |(_, rest)| rest).split('/').next().unwrap_or("");
    authority.rsplit_once(':').and_then(|(_, port)| port.parse().ok()).unwrap_or(80)
}

/// 🧰️ The output of a platform tool until it ends or the limit passes, when it is stopped.
fn output(program: &str, arguments: &[&str], limit: Duration) -> String {
    let Ok(mut child) = Command::new(program).args(arguments).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return String::new() };
    let Some(mut stdout) = child.stdout.take() else { return String::new() };
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut chunk = [0u8; 4096];
        while let Ok(read) = stdout.read(&mut chunk) { if read == 0 || sender.send(chunk[..read].to_vec()).is_err() { break; } }
    });
    let deadline = Instant::now() + limit;
    let mut bytes = Vec::new();
    while let Ok(chunk) = receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        bytes.extend(chunk);
        if bytes.len() > 256 * 1024 { break; }
    }
    let _ = child.kill();
    let _ = child.wait();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn parsed(word: &str) -> Option<IpAddr> { word.split('%').next()?.parse().ok().filter(|address| usable(*address)) }

fn discover(instance: &str, environment: &BTreeMap<String, String>) -> Vec<IpAddr> {
    if environment.get("SEMIO_FLEET_DISCOVERY").is_some_and(|value| value == "off") || environment.get("NODE_ENV").is_some_and(|value| value == "test") { return Vec::new(); }
    let mut found: Vec<IpAddr> = Vec::new();
    let mut add = |address: Option<IpAddr>| if let Some(address) = address { if !found.contains(&address) { found.push(address); } };
    if cfg!(target_os = "linux") {
        for line in output("avahi-browse", &["-rtp", SERVICE_TYPE], DISCOVERY).lines() {
            let fields: Vec<&str> = line.split(';').collect();
            if fields.first() == Some(&"=") && fields.get(3) == Some(&instance) { add(fields.get(7).and_then(|word| parsed(word))); }
        }
        return found;
    }
    let tool = if cfg!(windows) { "dns-sd.exe" } else { "dns-sd" };
    let lookup = output(tool, &["-L", instance, SERVICE_TYPE, "local"], DISCOVERY);
    let Some(host) = lookup.lines().find_map(|line| line.split_once("can be reached at ")?.1.split_whitespace().next()?.rsplit_once(':').map(|(host, _)| host.trim_end_matches('.').to_owned())) else { return found };
    for line in output(tool, &["-G", "v4v6", &host], DISCOVERY).lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.contains(&"Add") { add(words.iter().find_map(|word| parsed(word))); }
    }
    found
}

/// 🔎️ What is searched for and the bounds of the search.
pub struct Search<'a> {
    pub root: &'a Path, pub environment: &'a BTreeMap<String, String>, pub store: Option<&'a Path>, pub origin: &'a str,
    pub service: &'a str, pub port: u16, pub limit: Duration, pub cancelled: &'a dyn Fn() -> bool,
}

/// 🧭️ The first endpoint `probe` accepts, which is remembered for the next search.
pub fn resolve(search: &Search<'_>, probe: &dyn Fn(&str, Duration) -> bool) -> Option<String> {
    let key = format!("{}/{}", search.origin, search.service);
    let set = search.store.and_then(|store| mirror(search.root, store, search.origin)).or_else(|| mirrored(search.root, search.origin));
    let fresh = set.as_ref().is_some_and(Set::fresh);
    let last = last_good(search.root, &key).filter(|endpoint| port_of(endpoint) == search.port);
    let known = set.as_ref().map(|set| set.endpoints(search.port, true)).unwrap_or_default();
    let mut tried: Vec<String> = Vec::new();
    let mut stage = |candidates: &[String]| candidates.iter().find(|endpoint| {
        if (search.cancelled)() || tried.contains(*endpoint) { return false; }
        tried.push((*endpoint).clone());
        probe(endpoint, search.limit)
    }).cloned();
    let mut found = match &last {
        Some(endpoint) if set.is_none() || !fresh || known.contains(endpoint) => stage(std::slice::from_ref(endpoint)),
        _ => None,
    };
    if found.is_none() && fresh { found = stage(&known); }
    if found.is_none() && !(search.cancelled)() {
        let scheme = if last.as_ref().is_some_and(|endpoint| endpoint.starts_with("https")) { "https" } else { "http" };
        let discovered: Vec<String> = discover(search.origin, search.environment).into_iter().map(|address| match address {
            IpAddr::V4(address) => format!("{scheme}://{address}:{}", search.port),
            IpAddr::V6(address) => format!("{scheme}://[{address}]:{}", search.port),
        }).collect();
        found = stage(&discovered);
    }
    if found.is_none() && !fresh { found = stage(&known); }
    if let Some(endpoint) = &found { remember(search.root, &key, endpoint); }
    found
}
