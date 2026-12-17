//! 🌐️ Bounded single-hop downloads over the platform tools used by the bootstrap installer.
use std::io::{self, Read};
use std::net::IpAddr;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

const MARKER: &str = "@repo-runtime:";

#[derive(Debug)]
/// 🚧 Classifies bounded transport failures for the launcher.
pub enum Failure {
    Unavailable,
    Cancelled,
    Mirror,
    Redirect(String),
    TooLarge,
    Transport(String, bool),
}

fn target(url: &str) -> Option<bool> {
    if url.len() > 8192 || url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\') { return None; }
    let (scheme, tail) = url.split_once("://")?;
    let authority = tail.split(['/', '?', '#']).next()?;
    let authority = authority.rsplit('@').next()?;
    let host = if let Some(address) = authority.strip_prefix('[') {
        let (host, rest) = address.split_once(']')?;
        let _: std::net::Ipv6Addr = host.parse().ok()?;
        if !rest.is_empty() && !rest.strip_prefix(':').is_some_and(|port| port.parse::<u16>().is_ok()) { return None; }
        host
    } else {
        match authority.split_once(':') {
            Some((host, port)) if port.parse::<u16>().is_ok() => host,
            Some(_) => return None,
            None => authority,
        }
    };
    if host.is_empty() || host.contains(['%', '[', ']']) { return None; }
    let local = host == "localhost" || host.parse::<IpAddr>().is_ok_and(|address| match address {
        IpAddr::V6(address) => address.is_loopback() || address.to_ipv4_mapped().is_some_and(|mapped| mapped.is_loopback()),
        IpAddr::V4(address) => address.is_loopback(),
    });
    (scheme == "https" || (scheme == "http" && local)).then_some(local)
}

/// 🪟 Describes a source without exposing its credentials.
pub fn display(url: &str) -> String {
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) { return "invalid URL".into(); }
    let Some((scheme, tail)) = url.split_once("://") else { return "invalid URL".into(); };
    let tail = tail.split(['?', '#']).next().unwrap_or_default();
    let (authority, path) = tail.split_once('/').unwrap_or((tail, ""));
    let host = authority.rsplit('@').next().unwrap_or_default();
    if path.is_empty() { format!("{scheme}://{host}") } else { format!("{scheme}://{host}/{path}") }
}

/// 🛣 Selects the approved download origin and optional mirror.
pub fn source<'a>(base: &'a str, mirror: Option<&'a str>) -> Result<&'a str, Failure> {
    let chosen = mirror.unwrap_or("").trim_end_matches('/');
    let chosen = if chosen.is_empty() { base } else { chosen };
    if chosen.contains(['?', '#']) || target(chosen).is_none() { return Err(Failure::Mirror); }
    Ok(chosen)
}

#[derive(Clone, Copy)]
enum Port {
    Curl,
    #[cfg(unix)]
    Python,
    #[cfg(windows)]
    PowerShell,
}

impl Port {
    fn command(self, url: &str, local: bool, maximum: u64, remaining: Duration) -> Command {
        match self {
            Self::Curl => {
                let mut command = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
                command.args(["--disable", "--silent", "--show-error", "--globoff", "--proto", "=https,http",
                    "--tlsv1.2", "--connect-timeout", "30", "--max-time"])
                    .arg(remaining.as_secs().max(1).to_string())
                    .arg("--max-filesize").arg(maximum.to_string());
                if local { command.args(["--noproxy", "*"]); }
                command.args(["--output", "-", "--write-out", "%{stderr}\n@repo-runtime:%{http_code}\n%{redirect_url}\n", "--", url]);
                command
            }
            #[cfg(unix)]
            Self::Python => {
                let mut command = Command::new("python3");
                command.args(["-I", "-c", include_str!("🔌️ports/🐍️.py"), url, if local { "1" } else { "0" }]);
                command
            }
            #[cfg(windows)]
            Self::PowerShell => {
                let mut command = Command::new("powershell.exe");
                command.args(["-NoProfile", "-NonInteractive", "-Command", include_str!("🔌️ports/🔵️.ps1")])
                    .env("SEMIO_TRANSPORT_URL", url).env("SEMIO_TRANSPORT_LOCAL", if local { "1" } else { "0" });
                command
            }
        }
    }
}

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

struct Response { status: u16, location: String, body: Vec<u8> }

fn protocol_error() -> Failure { Failure::Transport("transfer returned an invalid response".into(), false) }

fn start_failure(error: io::Error) -> Failure {
    if error.kind() == io::ErrorKind::NotFound { Failure::Unavailable }
    else { Failure::Transport(error.to_string(), true) }
}

fn request(port: Port, url: &str, local: bool, pin: u64, deadline: Instant,
    cancel: &mut impl FnMut() -> bool, progress: &mut impl FnMut(u64)) -> Result<Response, Failure> {
    let mut command = port.command(url, local, pin, deadline.saturating_duration_since(Instant::now()));
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    let (child, _job) = {
        use semio_framework_process_owned_child::windows_child::{ChildJob, configure_console};
        configure_console(&mut command);
        ChildJob::spawn(&mut command, false).map_err(start_failure)?
    };
    #[cfg(unix)]
    let child = command.spawn().map_err(start_failure)?;
    let mut child = Process(child);
    let mut body = child.0.stdout.take().ok_or_else(protocol_error)?;
    let metadata = child.0.stderr.take().ok_or_else(protocol_error)?;
    let transferred = Arc::new(AtomicU64::new(0));
    let observed = Arc::clone(&transferred);
    let (body_out, body_in) = mpsc::sync_channel(1);
    let (meta_out, meta_in) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut buffer = [0; 65536];
        let result = (|| {
            while (bytes.len() as u64) <= pin {
                let remaining = (pin + 1 - bytes.len() as u64) as usize;
                let capacity = buffer.len().min(remaining);
                let read = body.read(&mut buffer[..capacity])?;
                if read == 0 { break; }
                bytes.extend_from_slice(&buffer[..read]);
                observed.store(bytes.len() as u64, Ordering::Relaxed);
            }
            Ok::<_, io::Error>(bytes)
        })();
        let _ = body_out.send(result);
    });
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = metadata.take(16385).read_to_end(&mut bytes).map(|_| bytes);
        let _ = meta_out.send(result);
    });
    let status = loop {
        if cancel() { return Err(Failure::Cancelled); }
        if Instant::now() >= deadline { return Err(Failure::Transport("download timed out".into(), true)); }
        let count = transferred.load(Ordering::Relaxed);
        if count > pin { return Err(Failure::TooLarge); }
        progress(count);
        if let Some(status) = child.0.try_wait().map_err(start_failure)? { break status; }
        std::thread::sleep(Duration::from_millis(50));
    };
    let body = body_in.recv_timeout(Duration::from_secs(1)).map_err(|_| protocol_error())?.map_err(start_failure)?;
    if body.len() as u64 > pin { return Err(Failure::TooLarge); }
    let metadata = meta_in.recv_timeout(Duration::from_secs(1)).map_err(|_| protocol_error())?.map_err(start_failure)?;
    if metadata.len() > 16384 { return Err(protocol_error()); }
    let metadata = String::from_utf8_lossy(&metadata);
    let mut response = metadata.lines().skip_while(|line| !line.starts_with(MARKER));
    let state: Option<u16> = response.next().and_then(|line| line.strip_prefix(MARKER)).and_then(|code| code.parse().ok());
    if !status.success() {
        let code = status.code().unwrap_or_default();
        if matches!(port, Port::Curl) && code == 63 { return Err(Failure::TooLarge); }
        if matches!(port, Port::Curl) && code == 2 { return Err(Failure::Unavailable); }
        return Err(Failure::Transport(format!("transfer exited with status {code}"), true));
    }
    let status = state.filter(|value| (100..=599).contains(value)).ok_or_else(protocol_error)?;
    Ok(Response { status, location: response.next().unwrap_or_default().into(), body })
}

fn hop(url: &str, local: bool, pin: u64, deadline: Instant,
    cancel: &mut impl FnMut() -> bool, progress: &mut impl FnMut(u64)) -> Result<Response, Failure> {
    match request(Port::Curl, url, local, pin, deadline, cancel, progress) {
        Err(Failure::Unavailable) => {
            #[cfg(unix)]
            let fallback = Port::Python;
            #[cfg(windows)]
            let fallback = Port::PowerShell;
            request(fallback, url, local, pin, deadline, cancel, progress)
        }
        result => result,
    }
}

fn follow(start: &str, pin: u64, deadline: Instant, cancel: &mut impl FnMut() -> bool,
    progress: &mut impl FnMut(u64)) -> Result<Vec<u8>, Failure> {
    let mut url = start.to_owned();
    for index in 0..10 {
        let local = target(&url).ok_or_else(|| Failure::Redirect(display(&url)))?;
        let response = hop(&url, local, pin, deadline, cancel, progress)?;
        match response.status {
            200 => {
                progress(response.body.len() as u64);
                return Ok(response.body);
            }
            301 | 302 | 303 | 307 | 308 if !response.location.is_empty() => {
                if index == 9 { return Err(Failure::Redirect(display(&response.location))); }
                url = response.location;
            }
            status => return Err(Failure::Transport(format!("HTTP {status}"), status >= 500)),
        }
    }
    Err(Failure::Redirect(display(&url)))
}

/// 📦 Reads the pinned archive with bounded progress and cancellation.
pub fn fetch(start: &str, pin: u64, mut cancel: impl FnMut() -> bool,
    mut progress: impl FnMut(u64)) -> Result<Vec<u8>, Failure> {
    let deadline = Instant::now() + Duration::from_secs(1800);
    for attempt in 1..=3 {
        if cancel() { return Err(Failure::Cancelled); }
        match follow(start, pin, deadline, &mut cancel, &mut progress) {
            Err(Failure::Transport(_, true)) if attempt < 3 && Instant::now() < deadline => {
                let until = Instant::now() + Duration::from_secs(attempt);
                while let Some(left) = until.checked_duration_since(Instant::now()) {
                    if cancel() { return Err(Failure::Cancelled); }
                    std::thread::sleep(left.min(Duration::from_millis(50)));
                }
            }
            result => return result,
        }
    }
    Err(Failure::Transport("download timed out".into(), false))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
