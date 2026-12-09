//! 📡️ A bounded HTTP/1.1 `GET` over plain TCP or, through a `Connector`, over TLS: the fleet's scheduler and cache answer on the trusted LAN over `http` and elsewhere over `https`; every call has a deadline, observes cancellation and stops reading at a byte limit. `get` uses the TLS backend of the platform for `https`; `get_via` takes any connector and the extra roots to trust.
//!
//! @see ../🪪️identity/🟦️.ts `fleetSignedFetchV1` for what rides on top

use std::io::{ErrorKind, Write};
use std::net::{TcpStream, ToSocketAddrs};
use semio_framework_repo_fleet_tls::{Channel, Connector, Error, Trust, Wait};

pub use semio_framework_repo_fleet_tls as tls;
use std::time::{Duration, Instant};

/// 📨️ One request.
pub struct Request<'a> {
    pub url: &'a str,
    pub headers: &'a [(String, String)],
    pub deadline: Instant,
    pub cancelled: &'a dyn Fn() -> bool,
    pub maximum_bytes: usize,
}

/// 📬️ One answer: the status, the headers (names in lowercase) and the body.
#[derive(Debug)]
pub struct Response { pub status: u16, pub headers: Vec<(String, String)>, pub body: Vec<u8> }

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> { self.headers.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str()) }
}

/// 🚨️ Why no answer came.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure { Unavailable(String), Cancelled, TooLarge, Unsupported }

/// 🔗️ The parts of an `http` URL.
pub struct Address { pub host: String, pub port: u16, pub target: String, pub secure: bool }

/// 🔗️ Splits an `http` or `https` URL; `None` for any other scheme or an unusable host.
pub fn address(url: &str) -> Option<Address> {
    let (secure, rest) = match url.strip_prefix("https://") { Some(rest) => (true, rest), None => (false, url.strip_prefix("http://")?) };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    let authority = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let (host, port) = match authority.strip_prefix('[') {
        Some(inner) => { let (host, after) = inner.split_once(']')?; (host, after.strip_prefix(':')) }
        None => match authority.rsplit_once(':') { Some((host, port)) => (host, Some(port)), None => (authority, None) },
    };
    let port = match port { Some(text) if !text.is_empty() => text.parse().ok()?, _ => if secure { 443 } else { 80 } };
    let target = tail.split('#').next().unwrap_or("");
    let target = if target.is_empty() { "/".to_owned() } else if target.starts_with('?') { format!("/{target}") } else { target.to_owned() };
    (!host.is_empty()).then(|| Address { host: host.to_owned(), port, target, secure })
}

fn wait(request: &Request<'_>) -> Result<Duration, Failure> {
    if (request.cancelled)() { return Err(Failure::Cancelled); }
    let left = request.deadline.saturating_duration_since(Instant::now());
    if left.is_zero() { Err(Failure::Unavailable("deadline".to_owned())) } else { Ok(left) }
}

fn fill(stream: &mut dyn Channel, buffer: &mut Vec<u8>, request: &Request<'_>) -> Result<usize, Failure> {
    let mut chunk = [0u8; 16384];
    loop {
        let left = wait(request)?;
        stream.set_read_timeout(Some(left.min(Duration::from_millis(50)))).map_err(|error| Failure::Unavailable(error.to_string()))?;
        match stream.read(&mut chunk) {
            Ok(count) => { buffer.extend_from_slice(&chunk[..count]); return Ok(count); }
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => continue,
            Err(error) => return Err(Failure::Unavailable(error.to_string())),
        }
    }
}

fn line_end(buffer: &[u8], from: usize) -> Option<usize> { buffer[from..].windows(2).position(|pair| pair == b"\r\n").map(|at| from + at) }

fn chunked(stream: &mut dyn Channel, mut buffer: Vec<u8>, request: &Request<'_>) -> Result<Vec<u8>, Failure> {
    let mut body = Vec::new();
    let mut at = 0;
    loop {
        let end = loop {
            if let Some(end) = line_end(&buffer, at) { break end; }
            if fill(stream, &mut buffer, request)? == 0 { return Err(Failure::Unavailable("truncated chunked body".to_owned())); }
        };
        let size = usize::from_str_radix(std::str::from_utf8(&buffer[at..end]).unwrap_or("").split(';').next().unwrap_or("").trim(), 16).map_err(|_| Failure::Unavailable("invalid chunk".to_owned()))?;
        at = end + 2;
        if size == 0 { return Ok(body); }
        if body.len() + size > request.maximum_bytes { return Err(Failure::TooLarge); }
        while buffer.len() < at + size + 2 { if fill(stream, &mut buffer, request)? == 0 { return Err(Failure::Unavailable("truncated chunk".to_owned())); } }
        body.extend_from_slice(&buffer[at..at + size]);
        at += size + 2;
    }
}

fn failure(error: Error) -> Failure {
    match error {
        Error::Cancelled => Failure::Cancelled,
        Error::Deadline => Failure::Unavailable("deadline".to_owned()),
        Error::Unavailable(text) => Failure::Unavailable(format!("tls unavailable: {text}")),
        Error::Handshake(text) => Failure::Unavailable(format!("tls handshake: {text}")),
        Error::Untrusted(text) => Failure::Unavailable(format!("tls certificate: {text}")),
    }
}

/// 📡️ Asks for a URL and reads the whole answer within the deadline and the byte limit; `https` goes through the TLS backend of the platform and the roots of the system.
pub fn get(request: &Request<'_>) -> Result<Response, Failure> { get_via(request, tls::system(), &Trust::default()) }

/// 📡️ Like `get`, with the connector that secures an `https` URL and the extra roots it trusts; a plain `http` URL never touches the connector.
pub fn get_via(request: &Request<'_>, connector: &dyn Connector, trust: &Trust) -> Result<Response, Failure> { exchange(request, "GET", None, connector, trust) }

/// 📮️ Posts a body (with its content type) and reads the whole answer under the same deadline, byte limit and connector rules as `get_via`.
pub fn post_via(request: &Request<'_>, content_type: &str, body: &[u8], connector: &dyn Connector, trust: &Trust) -> Result<Response, Failure> { exchange(request, "POST", Some((content_type, body)), connector, trust) }

fn exchange(request: &Request<'_>, method: &str, payload: Option<(&str, &[u8])>, connector: &dyn Connector, trust: &Trust) -> Result<Response, Failure> {
    let target = address(request.url).ok_or(Failure::Unsupported)?;
    let addresses = (target.host.as_str(), target.port).to_socket_addrs().map_err(|error| Failure::Unavailable(error.to_string()))?;
    let mut stream = None;
    let mut last = Failure::Unavailable("no address".to_owned());
    for candidate in addresses {
        match TcpStream::connect_timeout(&candidate, wait(request)?) { Ok(open) => { stream = Some(open); break; } Err(error) => last = Failure::Unavailable(error.to_string()) }
    }
    let stream = stream.ok_or(last)?;
    let _ = stream.set_nodelay(true);
    stream.set_write_timeout(Some(wait(request)?)).map_err(|error| Failure::Unavailable(error.to_string()))?;
    let mut stream: Box<dyn Channel> = if target.secure {
        let cancelled: &dyn Fn() -> bool = request.cancelled;
        connector.connect(&target.host, stream, trust, &Wait { deadline: request.deadline, cancelled }).map_err(failure)?
    } else { Box::new(stream) };
    let host = if target.host.contains(':') { format!("[{}]", target.host) } else { target.host.clone() };
    let mut text = format!("{method} {} HTTP/1.1\r\nhost: {host}:{}\r\nconnection: close\r\naccept: */*\r\n", target.target, target.port);
    if let Some((kind, body)) = payload { text.push_str(&format!("content-type: {kind}\r\ncontent-length: {}\r\n", body.len())); }
    for (name, value) in request.headers { text.push_str(&format!("{name}: {value}\r\n")); }
    text.push_str("\r\n");
    stream.write_all(text.as_bytes()).map_err(|error| Failure::Unavailable(error.to_string()))?;
    if let Some((_, body)) = payload { stream.write_all(body).map_err(|error| Failure::Unavailable(error.to_string()))?; }
    let mut buffer = Vec::new();
    let head = loop {
        if let Some(at) = buffer.windows(4).position(|window| window == b"\r\n\r\n") { break at; }
        if buffer.len() > 65536 { return Err(Failure::Unavailable("response head too large".to_owned())); }
        if fill(&mut *stream, &mut buffer, request)? == 0 { return Err(Failure::Unavailable("connection closed before the response".to_owned())); }
    };
    let head_text = String::from_utf8_lossy(&buffer[..head]).into_owned();
    let mut lines = head_text.split("\r\n");
    let status = lines.next().and_then(|line| line.split(' ').nth(1)).and_then(|code| code.parse::<u16>().ok()).ok_or_else(|| Failure::Unavailable("invalid status line".to_owned()))?;
    let headers: Vec<(String, String)> = lines.filter_map(|line| line.split_once(':')).map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_owned())).collect();
    let mut response = Response { status, headers, body: Vec::new() };
    let rest = buffer[head + 4..].to_vec();
    if response.header("transfer-encoding").is_some_and(|value| value.eq_ignore_ascii_case("chunked")) {
        response.body = chunked(&mut *stream, rest, request)?;
        return Ok(response);
    }
    let length = response.header("content-length").and_then(|value| value.parse::<usize>().ok());
    if length.is_some_and(|length| length > request.maximum_bytes) { return Err(Failure::TooLarge); }
    let mut body = rest;
    loop {
        if body.len() > request.maximum_bytes { return Err(Failure::TooLarge); }
        if length.is_some_and(|length| body.len() >= length) { body.truncate(length.unwrap_or(0)); break; }
        if fill(&mut *stream, &mut body, request)? == 0 {
            if length.is_some() { return Err(Failure::Unavailable("truncated body".to_owned())); }
            break;
        }
    }
    response.body = body;
    Ok(response)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
