//! 🖥️ Captures two bounded macOS image inventories from the native system tools.

use super::{MountedGraphRoster, LIMITS};
use crate::StoreIdentityError::{self, Cancelled, Unavailable};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

fn bounded(stream: impl Read) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    stream.take(LIMITS.bytes as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > LIMITS.bytes || bytes.iter().filter(|byte| **byte == b'\n').count() > LIMITS.lines {
        return Err(std::io::Error::other("image inventory exceeds the command limit"));
    }
    Ok(bytes)
}

fn capture(program: &str, args: &[&str], input: Option<Vec<u8>>, deadline: Instant, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, StoreIdentityError> {
    if cancelled() { return Err(Cancelled); }
    let mut child = Command::new(program).args(args).env_clear().env("LC_ALL","C").env("PATH","/usr/bin:/bin:/usr/sbin:/sbin")
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|_| Unavailable)?;
    let stdout = child.stdout.take().ok_or(Unavailable)?;
    let stderr = child.stderr.take().ok_or(Unavailable)?;
    let writer = input.zip(child.stdin.take()).map(|(bytes, mut stream)| thread::spawn(move || stream.write_all(&bytes)));
    let output = thread::spawn(move || bounded(stdout));
    let errors = thread::spawn(move || bounded(stderr));
    let status = loop {
        if cancelled() { break Err(Cancelled); }
        if Instant::now() >= deadline { break Err(Unavailable); }
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => thread::sleep(Duration::from_millis(5)),
            Err(_) => break Err(Unavailable),
        }
    };
    if status.is_err() { let _ = child.kill(); let _ = child.wait(); }
    let written = writer.map(|handle| handle.join().is_ok_and(|result| result.is_ok())).unwrap_or(true);
    let bytes = output.join().ok().and_then(Result::ok);
    let diagnostics = errors.join().ok().and_then(Result::ok);
    if !status?.success() || !written || !diagnostics.is_some_and(|text| text.iter().all(u8::is_ascii_whitespace)) { return Err(Unavailable); }
    bytes.ok_or(Unavailable)
}

impl MountedGraphRoster {
    /// 📸️ Obtains a matching pair of live inventories for an independently observed mount device.
    pub fn observe(root: &str, backing: &str, device: &str, deadline: Instant, cancelled: &dyn Fn() -> bool) -> Result<Self, StoreIdentityError> {
        let read = || {
            let plist = capture("/usr/bin/hdiutil", &["info","-plist"], None, deadline, cancelled)?;
            let images = capture("/usr/bin/plutil", &["-extract","images","json","-o","-","-"], Some(plist), deadline, cancelled)?;
            Self::read(std::str::from_utf8(&images).map_err(|_| Unavailable)?, root, backing, device, cancelled)
        };
        let first = read()?;
        let next = read()?;
        if first != next { return Err(StoreIdentityError::Changed); }
        Ok(next)
    }
}
