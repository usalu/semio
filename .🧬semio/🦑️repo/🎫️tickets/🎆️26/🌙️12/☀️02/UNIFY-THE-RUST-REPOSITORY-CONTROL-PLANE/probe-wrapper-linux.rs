//! 🐧️ Verifies the actual Linux wrapper with a Unix socket and physical child processes.
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

fn wait_for<T>(mut task: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(value) = task() { return value; }
        assert!(Instant::now() < end);
        sleep(Duration::from_millis(10));
    }
}

fn running(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()
        .and_then(|row| row.rsplit_once(')').and_then(|(_, data)| data.split_whitespace().next().map(str::to_owned)))
        .is_some_and(|state| !matches!(state.as_str(), "Z" | "X" | "x"))
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--leaf") {
        sleep(Duration::from_secs(60));
        return;
    }
    if std::env::args().next().as_deref() == Some("/compiler") {
        let leaf = Command::new("/broker-actor").arg("--leaf").spawn().unwrap();
        std::fs::write("pids.tmp", format!("{} {}", std::process::id(), leaf.id())).unwrap();
        std::fs::rename("pids.tmp", "pids").unwrap();
        sleep(Duration::from_secs(60));
        return;
    }
    std::fs::create_dir("/tmp/tree").unwrap();
    std::env::set_current_dir("/tmp/tree").unwrap();
    let socket = UnixListener::bind("broker.sock").unwrap();
    socket.set_nonblocking(true).unwrap();
    let mut child = Command::new("/wrapper").args(["/compiler", "--crate-name", "fixture", "unit.rs"])
        .env("SEMIO_BUILD_BROKER", "broker.sock").env("SEMIO_BUILD_PASS", "fixture").stderr(Stdio::piped()).spawn().unwrap();
    let mut connection = wait_for(|| socket.accept().ok()).0;
    connection.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
    let mut request = String::new();
    BufReader::new(&connection).read_line(&mut request).unwrap();
    assert!(request.contains("\"op\":\"admit\""));
    connection.write_all(b"{\"v\":1,\"op\":\"verdict\",\"admitted\":true}\n").unwrap();
    let pids = wait_for(|| {
        if !Path::new("pids").is_file() { return None; }
        let pids = std::fs::read_to_string("pids").unwrap();
        Some(pids.split_whitespace().map(|pid| pid.parse::<u32>().unwrap()).collect::<Vec<_>>())
    });
    assert_eq!(pids.len(), 2);
    for pid in pids.iter().copied() {
        let stat = std::fs::read(format!("/proc/{pid}/stat"));
        assert!(running(pid), "physical precondition for {pid}, /proc stat={stat:?}");
    }
    let before = Instant::now();
    drop(connection);
    let status = wait_for(|| child.try_wait().unwrap());
    assert_eq!(status.code(), Some(1));
    assert!(pids.iter().copied().all(|pid| !running(pid)));
    let output = child.wait_with_output().unwrap();
    assert!(String::from_utf8_lossy(&output.stderr).contains("compiler broker connection lost"));
    println!("SEMIO_COMPILER_WRAPPER_LINUX_PASS compiler={} linker={} elapsed_ms={}", pids[0], pids[1], before.elapsed().as_millis());
}
