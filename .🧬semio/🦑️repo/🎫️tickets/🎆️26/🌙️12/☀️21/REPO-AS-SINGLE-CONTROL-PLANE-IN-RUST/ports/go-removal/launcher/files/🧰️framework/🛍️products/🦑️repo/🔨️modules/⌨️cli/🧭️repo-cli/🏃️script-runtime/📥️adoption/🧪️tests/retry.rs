//! 🚀️ Rename retries and the adopted image, over the shared launcher cases.
use super::*;
use serde_json::json;
use std::time::Duration;

const PROVISION: &str = include_str!("../../../../../🚀️launcher/🧪️tests/🧫️fixtures/📥️provision-contract/🔣️.json");

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = base.join(format!("adopt-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tools")).unwrap();
        Self(root)
    }

    fn pin(&self, executable: &str, content: &[u8]) -> String {
        let image = self.0.join("tools").join(executable);
        fs::write(&image, content).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&image, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let archive = "a".repeat(64);
        let receipt = json!({"archive":archive,"executable":semio_framework_hash::sha256_hex(content),"bytes":content.len()});
        fs::write(self.0.join("tools").join(RECEIPT), receipt.to_string()).unwrap();
        archive
    }
}

impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn every_shared_rename_row_waits_and_ends_as_stated() {
    let cases: Value = serde_json::from_str(PROVISION).unwrap();
    for row in cases["renameRetries"].as_array().unwrap() {
        let outcomes: Vec<_> = row["outcomes"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect();
        let mut observed = (0usize, Vec::<u64>::new());
        let result = rename_retrying(&mut observed, |observed| {
            observed.0 += 1;
            match outcomes.get(observed.0 - 1).copied().unwrap_or("busy") {
                "ok" => Ok(()),
                "busy" => Err(io::Error::from(io::ErrorKind::ResourceBusy)),
                _ => Err(io::Error::from(io::ErrorKind::NotFound)),
            }
        }, |error| error.kind() == io::ErrorKind::ResourceBusy, |observed, wait| {
            observed.1.push(wait.as_millis() as u64);
            Ok(())
        });
        let ended = match result.map_err(|error| error.kind()) {
            Ok(()) => "landed",
            Err(io::ErrorKind::ResourceBusy) => "busy",
            Err(_) => "other",
        };
        assert_eq!(json!([observed.0, observed.1, observed.1.iter().sum::<u64>(), ended]),
            json!([row["calls"], row["waitsMs"], row["totalMs"], row["result"]]), "{}", row["id"]);
    }
}

#[test]
fn a_cancelled_wait_ends_the_retries() {
    let mut calls = 0;
    let result = rename_retrying(&mut calls, |calls| { *calls += 1; Err(io::ErrorKind::ResourceBusy.into()) }, |_| true,
        |_, _: Duration| Err(io::ErrorKind::Interrupted.into()));
    assert_eq!((calls, result.unwrap_err().kind()), (1, io::ErrorKind::Interrupted));
}

#[cfg(unix)]
#[test]
fn the_adopted_image_stays_executable() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new("mode");
    let archive = scratch.pin("bun", b"#!/bin/sh\n");
    let published = adopt(&scratch.0.join("tools"), &scratch.0.join("user"), "bun", &archive, 1 << 20, || false).unwrap();
    assert_eq!(fs::metadata(published).unwrap().permissions().mode() & 0o111, 0o111);
}

#[cfg(windows)]
#[test]
fn a_running_image_pins_its_directory() {
    let scratch = Scratch::new("running");
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32").join("ping.exe");
    let archive = scratch.pin("bun.exe", &fs::read(system).unwrap());
    let run = |directory: &str| std::process::Command::new(scratch.0.join(directory).join("bun.exe"))
        .args(["-n", "30", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
    let mut held = run("tools");
    let moved = fs::rename(scratch.0.join("tools"), scratch.0.join("moved"));
    let published = adopt(&scratch.0.join("tools"), &scratch.0.join("user"), "bun.exe", &archive, 1 << 24, || false);
    held.kill().unwrap();
    held.wait().unwrap();
    assert!(moved.is_err(), "a running image must pin its directory");
    published.unwrap();
    let mut adopted = run("user");
    let released = fs::rename(scratch.0.join("tools"), scratch.0.join("moved"));
    adopted.kill().unwrap();
    adopted.wait().unwrap();
    released.unwrap();
}
