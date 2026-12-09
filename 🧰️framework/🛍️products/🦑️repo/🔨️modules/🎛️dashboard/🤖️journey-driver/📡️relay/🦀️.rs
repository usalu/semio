//! 📡️ Private Unix socket relay that can cut the real dashboard transport without stopping its daemon.

use std::fs;
use std::io::{Read, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const SOCKET: &str = "p";
const PAUSE: &str = "pause";
const PAUSED: &str = "paused";
const DROP_START: &str = "drop-start";
const DROPPED: &str = "dropped.json";

pub struct Relay {
    forwarder: Option<std::thread::JoinHandle<()>>,
    stop: Arc<AtomicBool>,
    endpoint: PathBuf,
    original: String,
}

impl Relay {
    pub fn start(workspace: &crate::workspace::Workspace) -> Self {
        workspace.ok(&["daemon", "start"]);
        let endpoint = workspace.root.join(".🧬semio/🦑️repo/⚡️cache/🎛️dashboard/daemon.endpoint");
        let original = fs::read_to_string(&endpoint).unwrap();
        let mut receipt: serde_json::Value = serde_json::from_str(&original).unwrap();
        let upstream = receipt["endpoint"].as_str().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let forwarder = Some({ let (root, upstream, stop) = (workspace.root.clone(), PathBuf::from(upstream), stop.clone()); std::thread::spawn(move || forward(&root, &upstream, &stop)) });
        let relay = Self { forwarder, stop, endpoint, original };
        until_exists(&workspace.root.join(SOCKET));
        receipt["endpoint"] = SOCKET.into();
        fs::write(&relay.endpoint, serde_json::to_vec(&receipt).unwrap()).unwrap();
        relay
    }

    pub fn pause(&self, root: &Path) {
        fs::write(root.join(PAUSE), "").unwrap();
        until_exists(&root.join(PAUSED));
    }

    pub fn resume(&self, root: &Path) {
        fs::remove_file(root.join(PAUSE)).unwrap();
    }

    pub fn break_next_start(&self, root: &Path, admitted: bool) {
        fs::write(root.join(DROP_START), if admitted { "forward" } else { "drop" }).unwrap();
    }

    pub fn dropped_start(&self, root: &Path) -> serde_json::Value {
        until_exists(&root.join(PAUSED));
        serde_json::from_slice(&fs::read(root.join(DROPPED)).unwrap()).unwrap()
    }
}

impl Drop for Relay {
    fn drop(&mut self) {
        let _ = fs::write(&self.endpoint, &self.original);
        self.stop.store(true, Ordering::Relaxed);
        if let Some(forwarder) = self.forwarder.take() { let _ = forwarder.join(); }
    }
}

fn until_exists(path: &Path) {
    let deadline = Instant::now() + crate::steps::SLOW;
    while !path.exists() {
        assert!(Instant::now() < deadline, "relay did not create {}", path.display());
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn copy(mut from: UnixStream, mut to: UnixStream, gate: Arc<Mutex<()>>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut bytes = [0; 8192];
        while let Ok(count @ 1..) = from.read(&mut bytes) {
            let _guard = gate.lock().unwrap();
            if to.write_all(&bytes[..count]).is_err() { break; }
        }
        let _ = to.shutdown(Shutdown::Write);
    })
}

fn outbound(root: PathBuf, mut from: UnixStream, mut to: UnixStream, gate: Arc<Mutex<()>>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut length = [0; 4];
        while from.read_exact(&mut length).is_ok() {
            let size = u32::from_le_bytes(length) as usize;
            if !(1..=16 * 1024 * 1024).contains(&size) { break; }
            let mut frame = vec![0; size];
            if from.read_exact(&mut frame).is_err() { break; }
            if frame[0] == 1 && root.join(DROP_START).exists()
                && serde_json::from_slice::<serde_json::Value>(&frame[1..]).is_ok_and(|message| message["type"] == "spawn_group")
                && let Ok(mode) = fs::read_to_string(root.join(DROP_START))
            {
                let _guard = gate.lock().unwrap();
                fs::remove_file(root.join(DROP_START)).unwrap();
                if mode == "forward" {
                    to.write_all(&length).unwrap();
                    to.write_all(&frame).unwrap();
                }
                fs::write(root.join(DROPPED), &frame[1..]).unwrap();
                fs::write(root.join(PAUSE), "").unwrap();
                let _ = from.shutdown(Shutdown::Both);
                let _ = to.shutdown(Shutdown::Both);
                return;
            }
            if to.write_all(&length).and_then(|()| to.write_all(&frame)).is_err() { break; }
        }
        let _ = to.shutdown(Shutdown::Write);
    })
}

fn forward(root: &Path, daemon: &Path, stop: &AtomicBool) {
    let listener = UnixListener::bind(root.join(SOCKET)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut connections: Vec<(UnixStream, UnixStream, std::thread::JoinHandle<()>, std::thread::JoinHandle<()>)> = Vec::new();
    let deadline = Instant::now() + 4 * crate::steps::SLOW;
    let mut paused = false;
    while Instant::now() < deadline && !stop.load(Ordering::Relaxed) {
        let pause = root.join(PAUSE).exists();
        if pause && !paused {
            for (client, daemon, _, _) in connections.drain(..) {
                let _ = client.shutdown(Shutdown::Both);
                let _ = daemon.shutdown(Shutdown::Both);
            }
            fs::write(root.join(PAUSED), "").unwrap();
        } else if paused && !pause {
            fs::remove_file(root.join(PAUSED)).unwrap();
        }
        paused = pause;
        if let Ok((client, _)) = listener.accept()
            && !paused
            && let Ok(daemon) = UnixStream::connect(daemon)
        {
            client.set_nonblocking(false).unwrap();
            let gate = Arc::new(Mutex::new(()));
            let outgoing = outbound(root.to_path_buf(), client.try_clone().unwrap(), daemon.try_clone().unwrap(), gate.clone());
            let incoming = copy(daemon.try_clone().unwrap(), client.try_clone().unwrap(), gate);
            connections.push((client, daemon, outgoing, incoming));
        }
        connections.retain(|(_, _, outgoing, incoming)| !outgoing.is_finished() || !incoming.is_finished());
        std::thread::sleep(Duration::from_millis(10));
    }
}
