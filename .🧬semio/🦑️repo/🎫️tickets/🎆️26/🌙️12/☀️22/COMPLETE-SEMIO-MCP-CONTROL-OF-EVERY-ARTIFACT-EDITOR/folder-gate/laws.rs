//! 🚪️ A native and a script writer append to one folder log at the same time: every record of both stays whole and in the
//! order its writer wrote it. Needs Bun (`SEMIO_BUN`, else `bun`, else the runtime the repository keeps in the user cache).
use super::*;
use std::io::{BufRead, Read};

const EACH: usize = 1000;

fn bun() -> std::path::PathBuf {
    if let Some(named) = std::env::var_os("SEMIO_BUN") {
        return named.into();
    }
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(std::path::PathBuf::from).unwrap_or_default();
    let name = if cfg!(windows) { "bun.exe" } else { "bun" };
    let kept = ["Library/Caches", ".cache", "AppData/Local"].iter().filter_map(|cache| std::fs::read_dir(home.join(cache).join("semio/runtimes/bun")).ok()).flatten().flatten().map(|entry| entry.path().join(name)).find(|path| path.is_file());
    if std::process::Command::new(name).arg("--version").output().is_ok() { name.into() } else { kept.expect("this law needs Bun: set SEMIO_BUN") }
}

/// 🔎️ The document keys of the log's records, after checking that each record is whole.
fn keys(path: &std::path::Path) -> Vec<String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path).expect("log").read_to_end(&mut bytes).expect("read the log");
    let (mut at, mut keys) = (0, Vec::new());
    while at < bytes.len() {
        assert_eq!(&bytes[at..at + 8], FOLDER_EVENT_MAGIC, "record {} starts at {at}", keys.len());
        let length = u64::from_le_bytes(bytes[at + 8..at + 16].try_into().expect("length")) as usize;
        let checksum = u64::from_le_bytes(bytes[at + 16..at + 24].try_into().expect("checksum"));
        let payload = &bytes[at + 24..at + 24 + length];
        assert_eq!(payload.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)), checksum, "record {} is whole", keys.len());
        let key = u32::from_le_bytes(payload[9..13].try_into().expect("key length")) as usize;
        keys.push(String::from_utf8(payload[13..13 + key].to_vec()).expect("document id"));
        at += 24 + length;
    }
    keys
}

#[test]
fn folder_gate_keeps_every_record_of_a_native_and_a_script_writer() {
    let root = std::env::temp_dir().join(format!("semio-folder-gate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join(".semio")).expect("folder");
    let storage = FolderEventLogStorage::new(root.clone());
    let writer = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🤝️writers/✍️writer.ts");
    let mut script = std::process::Command::new(bun()).arg(writer).arg(storage.event_path()).arg(EACH.to_string()).stdout(std::process::Stdio::piped()).spawn().expect("script writer");
    let mut ready = String::new();
    std::io::BufReader::new(script.stdout.take().expect("piped")).read_line(&mut ready).expect("script writer starts");
    assert_eq!(ready.trim(), "ready");
    for index in 0..EACH {
        semio_framework_async::block_on(storage.write(&format!("native-{index}"), "law.schema", &[(index % 251) as u8; 64], b"")).expect("native save");
    }
    assert!(script.wait().expect("script writer").success(), "the script writer failed");
    let keys = keys(&storage.event_path());
    for writer in ["native", "script"] {
        let own: Vec<&str> = keys.iter().map(String::as_str).filter(|key| key.starts_with(writer)).collect();
        assert_eq!(own, (0..EACH).map(|index| format!("{writer}-{index}")).collect::<Vec<_>>(), "{writer}: every record, in order");
    }
    let _ = std::fs::remove_dir_all(root);
}
