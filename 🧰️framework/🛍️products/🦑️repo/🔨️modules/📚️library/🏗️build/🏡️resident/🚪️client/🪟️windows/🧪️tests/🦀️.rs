//! 🧪️ Exercises native pipe ownership, timed completion and the cross-language endpoint vectors.
use super::*;
use std::ffi::{OsStr, c_void};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateNamedPipeW(
        name: *const u16, open_mode: u32, pipe_mode: u32, instances: u32,
        output_size: u32, input_size: u32, timeout: u32, attributes: *const c_void,
    ) -> RawHandle;
    fn ConnectNamedPipe(pipe: RawHandle, overlap: *mut win::Overlapped) -> i32;
}

#[test]
fn shared_endpoint_vectors_follow_windows_realpath_and_profile() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows {
        let root = row["canonicalRoot"].as_str().unwrap();
        let profile = Path::new(row["profile"].as_str().unwrap());
        let (endpoint, key, worktree) = locations(root, profile);
        assert_eq!(raw_spelling(root), row["root"]);
        assert_eq!(endpoint, row["endpoint"]);
        assert_eq!(key.to_str().unwrap(), row["key"]);
        assert_eq!(worktree, row["worktree"]);
    }
}

#[test]
fn a_kernel_pipe_validates_the_server_sid_and_preserves_binary_data() {
    let endpoint = format!(r"\\.\pipe\semio-repo-windows-transport-test-{}", std::process::id());
    let name: Vec<_> = OsStr::new(&endpoint).encode_wide().chain([0]).collect();
    let raw = unsafe { CreateNamedPipeW(name.as_ptr(), 3, 0, 1, 4096, 4096, 250, null()) };
    assert_ne!(raw as isize, -1, "{}", io::Error::last_os_error());
    let mut server = unsafe { File::from_raw_handle(raw) };
    let client = dial(Path::new(&endpoint)).unwrap();
    if unsafe { ConnectNamedPipe(raw, null_mut()) } == 0 {
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(535));
    }
    assert!(same_account(&client).unwrap());
    let event = last_handle(unsafe { win::CreateEventW(null(), 1, 0, null()) }).unwrap();
    let mut channel = Channel { pipe: &client, event: &event };
    let mut bytes = [0; 3];
    assert_eq!(channel.read(&mut bytes).unwrap_err().kind(), io::ErrorKind::TimedOut);
    channel.write_all(&[0xF5, 0, 0x24]).unwrap();
    server.read_exact(&mut bytes).unwrap();
    assert_eq!(bytes, [0xF5, 0, 0x24]);
    server.write_all(&[0, 0xFF, 0x2A]).unwrap();
    channel.read_exact(&mut bytes).unwrap();
    assert_eq!(bytes, [0, 0xFF, 0x2A]);
    drop(server);
    assert_eq!(channel.read(&mut bytes).unwrap(), 0);
}

#[test]
fn a_regular_file_provides_no_pipe_server_identity() {
    let file = File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    assert!(same_account(&file).is_err());
}
