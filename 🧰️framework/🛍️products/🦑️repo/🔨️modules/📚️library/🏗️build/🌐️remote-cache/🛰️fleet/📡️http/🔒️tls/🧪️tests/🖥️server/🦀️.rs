//! 🖥️ A local TLS server for tests: `openssl s_server` with a self-made certificate (valid for `localhost` and `127.0.0.1`, two days), answering the first request it reads with a fixed response. No network beyond the loopback; `None` when the `openssl` tool is missing.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::time::{Duration, Instant};

pub struct Server { pub port: u16, pub root_pem: Vec<u8>, child: Child, _release: Sender<()>, directory: PathBuf }

static COUNTER: AtomicU32 = AtomicU32::new(0);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

const CONFIGURATION: &str = "[req]\ndistinguished_name = name\nx509_extensions = extensions\nprompt = no\n[name]\nCN = localhost\n[extensions]\nsubjectAltName = DNS:localhost,IP:127.0.0.1\nextendedKeyUsage = serverAuth\nkeyUsage = digitalSignature,keyEncipherment\nbasicConstraints = CA:FALSE\n";

/// 🖥️ Starts a server that answers the first request it reads with `response`.
pub fn start(response: Vec<u8>) -> Option<Server> {
    let directory = std::env::temp_dir().join(format!("semio-tls-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst)));
    std::fs::create_dir_all(&directory).ok()?;
    let configuration = directory.join("openssl.cnf");
    std::fs::write(&configuration, CONFIGURATION).ok()?;
    let (certificate, key) = (directory.join("certificate.pem"), directory.join("key.pem"));
    let made = Command::new("openssl").args(["req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2", "-config"]).arg(&configuration).arg("-keyout").arg(&key).arg("-out").arg(&certificate).stdout(Stdio::null()).stderr(Stdio::null()).status().ok()?;
    if !made.success() { return None; }
    let port = TcpListener::bind("127.0.0.1:0").ok()?.local_addr().ok()?.port();
    let mut child = Command::new("openssl").args(["s_server", "-quiet", "-accept", &port.to_string(), "-cert"]).arg(&certificate).arg("-key").arg(&key).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut stdin = child.stdin.take()?;
    let mut stdout = child.stdout.take()?;
    let (release, wait) = channel::<()>();
    std::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut chunk = [0u8; 1024];
        while !seen.windows(4).any(|window| window == b"\r\n\r\n") {
            match stdout.read(&mut chunk) { Ok(0) | Err(_) => return, Ok(count) => seen.extend_from_slice(&chunk[..count]) }
        }
        let _ = stdin.write_all(&response);
        let _ = stdin.flush();
        let _ = wait.recv();
    });
    let started = Instant::now();
    while TcpStream::connect(("127.0.0.1", port)).is_err() {
        if started.elapsed() > Duration::from_secs(10) { let _ = child.kill(); return None; }
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(200));
    let root_pem = std::fs::read(&certificate).ok()?;
    Some(Server { port, root_pem, child, _release: release, directory })
}
