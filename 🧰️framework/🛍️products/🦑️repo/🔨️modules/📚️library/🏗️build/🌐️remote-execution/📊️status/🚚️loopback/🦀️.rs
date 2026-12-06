//! 🔌️ Performs one bounded HTTP transaction on an explicitly configured numeric loopback socket.
use super::{environment_name, filled, limit, POLICY, POLICY_VALUE, SCHEMA, WIRE};
use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

const LIBRARY: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";

pub(super) fn supports(root: &Path) -> bool {
    authored(root, &[
        ("🔣️policy.json", POLICY),
        ("🏃️execution/🧬️schema/🌐️remote-execution.json", SCHEMA),
        ("🌐️remote-execution/📊️status/🧬️schema/🔣️.json", WIRE),
    ])
}

pub(super) fn authored(root: &Path, documents: &[(&str, &str)]) -> bool {
    let build = root.join(LIBRARY);
    documents.iter().all(|(path, expected)| {
        let path = build.join(path);
        if !path.symlink_metadata().is_ok_and(|meta| meta.is_file() && meta.len() == expected.len() as u64) { return false; }
        let mut bytes = Vec::with_capacity(expected.len());
        std::fs::File::open(path).and_then(|file| file.take(expected.len() as u64 + 1).read_to_end(&mut bytes)).is_ok()
            && bytes == expected.as_bytes()
    })
}

/// 📍️ A local transaction with the credential derived from the status or operator policy.
pub struct Local { address: SocketAddr, pub(super) bearer: Option<String> }

impl Local {
    pub(super) fn configured(join: &str, read: bool, env: &impl Fn(&str) -> Option<String>) -> Option<Self> {
        let cache = &POLICY_VALUE["remoteCache"];
        let cache_endpoint = cache["environment"]["endpoint"].as_str()?;
        let cache_token_override = cache["environment"]["tokenEnvironment"].as_str()?;
        if [cache_endpoint, cache_token_override, "HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"]
            .iter().any(|name| filled(env, name).is_some()) { return None; }
        let address = address(join)?;
        let tokens = &cache["server"]["tokenEnvironment"];
        let bearer = [Some(environment_name("workerToken")), tokens["write"].as_str(),
            read.then(|| tokens["read"].as_str()).flatten(), cache["defaults"]["tokenEnvironment"].as_str()]
            .into_iter().flatten().find_map(|name| filled(env, name));
        if bearer.as_ref().is_some_and(|token| token.len() > 4096 || !token.bytes().all(|byte| (0x21..=0x7e).contains(&byte))) { return None; }
        Some(Self { address, bearer })
    }
}

pub(super) fn address(value: &str) -> Option<SocketAddr> {
    let tail = value.strip_prefix("http://")?;
    let authority = tail.trim_end_matches('/');
    let socket: SocketAddr = authority.parse().ok()?;
    let IpAddr::V6(v6) = socket.ip() else {
        return (socket.ip().to_string() == "127.0.0.1" && socket.port() > 0).then_some(socket);
    };
    (v6.is_loopback() && socket.port() > 0 && authority.starts_with("[::1]:")).then_some(socket)
}

fn interrupted() -> io::Error { io::ErrorKind::Interrupted.into() }
fn invalid() -> io::Error { io::ErrorKind::InvalidData.into() }

fn active(deadline: Instant, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    if cancelled() { return Err(interrupted()); }
    if Instant::now() >= deadline { return Err(io::ErrorKind::TimedOut.into()); }
    Ok(())
}

fn retry(error: &io::Error) -> bool {
    matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut)
}

impl Local {
    pub(super) fn request(self, method: &str, path: &str, timeout: Duration, maximum_body: usize, cancelled: &dyn Fn() -> bool) -> io::Result<(u16, Vec<u8>)> {
        let deadline = Instant::now() + timeout;
        active(deadline, cancelled)?;
        let connect = Duration::from_millis(limit("loopbackConnectMilliseconds") as u64);
        let mut stream = TcpStream::connect_timeout(&self.address, timeout.min(connect))?;
        let quantum = Some(Duration::from_millis(limit("loopbackPollMilliseconds") as u64));
        stream.set_read_timeout(quantum)?;
        stream.set_write_timeout(quantum)?;
        let mut headers = format!("{method} {path} HTTP/1.1\r\nHost: {}\r\nContent-Length: 0\r\nConnection: close\r\n", self.address);
        if let Some(token) = self.bearer { headers.push_str(&format!("Authorization: Bearer {token}\r\n")); }
        headers.push_str("\r\n");
        let mut pending = headers.as_bytes();
        while !pending.is_empty() {
            active(deadline, cancelled)?;
            match stream.write(pending) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(n) => pending = &pending[n..],
                Err(error) if retry(&error) => {},
                Err(error) => return Err(error),
            }
        }
        let mut response = Vec::new();
        let mut buffer = [0; 8192];
        let (mut scan, mut head) = (0, None);
        loop {
            active(deadline, cancelled)?;
            match stream.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => response.extend_from_slice(&buffer[..n]),
                Err(error) if retry(&error) => continue,
                Err(error) => return Err(error),
            }
            if head.is_none() {
                if let Some(boundary) = response[scan..].windows(4).position(|bytes| bytes == b"\r\n\r\n") {
                    let end = scan + boundary + 4;
                    if end > limit("loopbackMaximumHeaderBytes") { return Err(invalid()); }
                    head = Some((end, parse_header(&response[..end-4], maximum_body)?));
                } else if response.len() > limit("loopbackMaximumHeaderBytes") { return Err(invalid()); }
                scan = response.len().saturating_sub(3);
            }
            if let Some((end, (status, size))) = head {
                if !(200..300).contains(&status) { return Ok((status, Vec::new())); }
                if response.len() - end > maximum_body { return Err(invalid()); }
                if let Some(size) = size {
                    if response.len() - end > size { return Err(invalid()); }
                    if response.len() - end == size { return Ok((status, response.split_off(end))); }
                }
            }
        }
        if let Some((end, (status, None))) = head { return Ok((status, response.split_off(end))); }
        Err(invalid())
    }
}

fn parse_header(bytes: &[u8], maximum_body: usize) -> io::Result<(u16, Option<usize>)> {
    let mut lines = std::str::from_utf8(bytes).map_err(|_| invalid())?.split("\r\n");
    let status = lines.next().and_then(|line| line.strip_prefix("HTTP/1.1 ").or_else(|| line.strip_prefix("HTTP/1.0 ")))
        .and_then(|status| status.split(' ').next()).filter(|value| value.len() == 3)
        .and_then(|code| code.parse::<u16>().ok()).filter(|code| (200..600).contains(code)).ok_or_else(invalid)?;
    let mut length = None;
    for (name, value) in lines.map(|line| line.split_once(':')).collect::<Option<Vec<_>>>().ok_or_else(invalid)? {
        if name.eq_ignore_ascii_case("transfer-encoding") && (200..300).contains(&status) { return Err(invalid()); }
        if name.eq_ignore_ascii_case("content-length") && (200..300).contains(&status) {
            if length.is_some() { return Err(invalid()); }
            length = Some(value.trim().parse::<usize>().ok().filter(|size| *size <= maximum_body).ok_or_else(invalid)?);
        }
    }
    Ok((status, length))
}

