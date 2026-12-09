//! 🔒️ The TLS seam of the fleet readers. TLS 1.3 is not written here: a handshake, a certificate chain and a cipher suite are exactly what must come from the platform, so the seam is a small interface (`Connector`) and the backends are the system libraries, reached by FFI without a crate and without a link-time dependency on anything the platform does not ship: Security.framework on macOS, SChannel on windows, and the OpenSSL of the machine (`libssl`, found with `dlopen` at run time) elsewhere. Every connect observes a deadline and cancellation like the plain client.
//!
//! Plug in: `system()` for the platform backend, `Cleartext` for tests, or any `Connector` of the caller; `Trust::roots_pem` adds root certificates (a private CA, a pinned self-signed certificate) to the trust of the system.
//!
//! @see ../🦀️.rs `get_via`

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

#[cfg(target_os = "macos")]
#[path = "🍎️macos/🦀️.rs"]
pub mod macos;
#[cfg(unix)]
#[path = "🐧️openssl/🦀️.rs"]
pub mod openssl;
#[cfg(windows)]
#[path = "🪟️schannel/🦀️.rs"]
pub mod schannel;

/// 🔗️ A bidirectional byte stream whose reads end after a timeout with `WouldBlock` or `TimedOut`, so the caller can look at its deadline and at cancellation between the waits.
pub trait Channel: Read + Write {
    /// ⏱️ Bounds one wait of a read; `None` waits without a bound.
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> io::Result<()>;
}

impl Channel for TcpStream {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> io::Result<()> { TcpStream::set_read_timeout(self, timeout) }
}

/// 🛡️ The roots a server certificate may chain to besides the roots of the system: certificates in PEM (a private CA, a pinned self-signed certificate).
#[derive(Debug, Default, Clone)]
pub struct Trust { pub roots_pem: Vec<Vec<u8>> }

/// ⏳️ The deadline and the cancellation of one connect.
pub struct Wait<'a> { pub deadline: Instant, pub cancelled: &'a dyn Fn() -> bool }

impl Wait<'_> {
    /// ⏳️ The time left, or why to stop.
    pub fn left(&self) -> Result<Duration, Error> {
        if (self.cancelled)() { return Err(Error::Cancelled); }
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() { Err(Error::Deadline) } else { Ok(left) }
    }
}

/// 🚨️ Why no secure channel came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Cancelled,
    Deadline,
    /// 🚫️ No backend of this platform could be used (a library that is not installed).
    Unavailable(String),
    /// 🤝️ The handshake failed.
    Handshake(String),
    /// 🛡️ The certificate of the server is not trusted for the host.
    Untrusted(String),
}

/// 🔌️ Turns a connected TCP stream into a secure channel to `host` (its name goes into the server name indication and the certificate check).
pub trait Connector {
    fn connect(&self, host: &str, tcp: TcpStream, trust: &Trust, wait: &Wait<'_>) -> Result<Box<dyn Channel>, Error>;
}

/// 🎭️ A connector that does not encrypt, for tests of the code around it; never a backend.
pub struct Cleartext;

impl Connector for Cleartext {
    fn connect(&self, _host: &str, tcp: TcpStream, _trust: &Trust, _wait: &Wait<'_>) -> Result<Box<dyn Channel>, Error> { Ok(Box::new(tcp)) }
}

#[cfg(not(any(unix, windows)))]
struct Missing;

#[cfg(not(any(unix, windows)))]
impl Connector for Missing {
    fn connect(&self, _host: &str, _tcp: TcpStream, _trust: &Trust, _wait: &Wait<'_>) -> Result<Box<dyn Channel>, Error> { Err(Error::Unavailable("no TLS backend on this platform".to_owned())) }
}

/// 🔒️ The backend of this platform.
pub fn system() -> &'static dyn Connector {
    #[cfg(target_os = "macos")]
    { &macos::SecureTransport }
    #[cfg(all(unix, not(target_os = "macos")))]
    { &openssl::System }
    #[cfg(windows)]
    { &schannel::Schannel }
    #[cfg(not(any(unix, windows)))]
    { &Missing }
}

/// 📜️ The DER of every `CERTIFICATE` block of a PEM text.
pub fn certificates(pem: &[u8]) -> Vec<Vec<u8>> {
    let text = String::from_utf8_lossy(pem);
    let mut out = Vec::new();
    let mut rest = text.as_ref();
    while let Some(start) = rest.find("-----BEGIN CERTIFICATE-----") {
        let after = &rest[start + 27..];
        let Some(end) = after.find("-----END CERTIFICATE-----") else { break };
        if let Some(der) = base64(&after[..end]) { out.push(der); }
        rest = &after[end + 25..];
    }
    out
}

fn base64(text: &str) -> Option<Vec<u8>> {
    let (mut out, mut bits, mut count) = (Vec::new(), 0u32, 0u32);
    for byte in text.bytes().filter(|byte| !byte.is_ascii_whitespace() && *byte != b'=') {
        let value = match byte { b'A'..=b'Z' => byte - b'A', b'a'..=b'z' => byte - b'a' + 26, b'0'..=b'9' => byte - b'0' + 52, b'+' => 62, b'/' => 63, _ => return None };
        bits = (bits << 6) | u32::from(value);
        count += 6;
        if count >= 8 { count -= 8; out.push((bits >> count) as u8); bits &= (1 << count) - 1; }
    }
    Some(out)
}

#[cfg(all(test, unix))]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
