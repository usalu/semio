use super::PeerProcess;
use semio_framework_process_identity::{OwnerObservation, observe};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const ROOT: &str = "SEMIO_CARGO_PEER_TEST_ROOT";
const SERVER: &str = "SEMIO_CARGO_PEER_TEST_SERVER";
const CLIENT: &str = "SEMIO_CARGO_PEER_TEST_CLIENT";
const TIME: Duration = Duration::from_secs(3);

fn child(mode: &str, value: &str, cwd: &Path) -> Child {
    let (_, module) = module_path!().split_once("::").unwrap();
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("{module}::controlled_child_has_kernel_provenance")])
        .env_remove(SERVER)
        .env_remove(CLIENT)
        .env(mode, value)
        .current_dir(cwd)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap()
}

fn wait(child: &mut Child) {
    let deadline = Instant::now() + TIME;
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success(), "controlled peer child: {status}");
            return;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("controlled peer child did not exit");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn handshake(mut wire: impl Read + Write) {
    wire.write_all(b"claimed-pid=0\n").unwrap();
    let mut acknowledged = [0];
    wire.read_exact(&mut acknowledged).unwrap();
    assert_eq!(acknowledged, [1]);
}

fn report(mut wire: impl Read + Write, peer: Option<PeerProcess>, child: &mut Child) {
    let peer = peer.expect("kernel peer");
    let own = observe(u64::from(std::process::id())).expect("server process birth");
    assert_eq!(peer.process().pid, u64::from(child.id()));
    assert!(peer.inside(own));
    assert!(!peer.inside(peer.process()));
    assert!(!peer.inside(OwnerObservation { start_ms: own.start_ms + 1, ..own }));

    let mut untrusted = [0; 14];
    wire.read_exact(&mut untrusted).unwrap();
    assert_eq!(&untrusted, b"claimed-pid=0\n");
    wire.write_all(&[1]).unwrap();
    wait(child);
    assert!(!peer.inside(own));
}

#[cfg(unix)]
fn connect_child(endpoint: &str) {
    use semio_framework_process_identity::{observe_process_link, socket_peer::verify_unix_peer};
    let own = u64::from(std::process::id());
    let parent = observe_process_link(own).expect("fixture parent").parent;
    let expected = observe(parent).expect("parent before connect");
    let stream = std::os::unix::net::UnixStream::connect(endpoint).unwrap();
    stream.set_read_timeout(Some(TIME)).unwrap();
    for row in include_str!("local-server.tsv").lines().skip(1) {
        let (candidate, accepted) = row.split_once('\t').unwrap();
        let claimed = match candidate {
            "parent" => expected,
            "wrong-pid" => OwnerObservation { pid: own, ..expected },
            "wrong-birth" => OwnerObservation { start_ms: expected.start_ms + 1, ..expected },
            "wrong-boot" => OwnerObservation { boot_at_ms: expected.boot_at_ms + 1, ..expected },
            _ => panic!("{row}"),
        };
        let verified = verify_unix_peer(&stream, claimed);
        assert_eq!(verified.is_some(), accepted == "yes", "{candidate}");
        if let Some(verified) = verified {
            assert_eq!(verified.pid, parent);
            assert_eq!(verified.start_ms, expected.start_ms);
            assert_eq!(verified.boot_at_ms, expected.boot_at_ms);
        }
    }
    handshake(stream);
}

#[cfg(unix)]
fn server() {
    use std::os::unix::net::UnixListener;
    let listener = UnixListener::bind("peer.sock").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut client = child(CLIENT, "peer.sock", Path::new("."));
    let deadline = Instant::now() + TIME;
    let stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    let _ = client.kill();
                    let _ = client.wait();
                    panic!("no controlled peer connected");
                }
            }
            Err(error) => panic!("controlled peer accept: {error}"),
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    stream.set_nonblocking(false).unwrap();
    stream.set_read_timeout(Some(TIME)).unwrap();
    let peer = super::observe_unix(&stream);
    let measured = peer.expect("broker client's kernel observation").process();
    let birth = semio_framework_process_identity::observe_process_link(u64::from(client.id())).expect("live client birth");
    assert_eq!(measured.pid, u64::from(client.id()));
    assert_eq!(measured.start_ms, birth.start_ms);
    assert_eq!(Some(measured.boot_at_ms), semio_framework_process_identity::boot_epoch());
    report(stream, peer, &mut client);
}

#[cfg(windows)]
fn connect_child(endpoint: &str) {
    let stream = std::fs::OpenOptions::new().read(true).write(true).open(endpoint).unwrap();
    handshake(stream);
}

#[cfg(windows)]
fn server() {
    use std::{ffi::c_void, os::windows::io::FromRawHandle, ptr};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateNamedPipeW(name: *const u16, open_mode: u32, pipe_mode: u32, instances: u32, output: u32, input: u32, timeout: u32, attributes: *mut c_void) -> *mut c_void;
        fn ConnectNamedPipe(pipe: *mut c_void, overlapped: *mut c_void) -> i32;
    }
    const PIPE_ACCESS_DUPLEX: u32 = 3;
    const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x00080000;
    let endpoint = format!(r"\\.\pipe\semio-peer-fixture-{}", std::process::id());
    let name: Vec<_> = endpoint.encode_utf16().chain([0]).collect();
    let handle = unsafe { CreateNamedPipeW(name.as_ptr(), PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE, super::LOCAL_PIPE_MODE, 1, 512, 512, 0, ptr::null_mut()) };
    assert_ne!(handle as isize, -1, "local named pipe: {}", std::io::Error::last_os_error());
    let file = unsafe { std::fs::File::from_raw_handle(handle) };
    let mut client = child(CLIENT, &endpoint, Path::new("."));
    let connected = unsafe { ConnectNamedPipe(handle, ptr::null_mut()) } != 0;
    assert!(connected || std::io::Error::last_os_error().raw_os_error() == Some(535));
    let peer = super::observe_local_pipe(&file);
    report(file, peer, &mut client);
}

#[test]
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn controlled_child_has_kernel_provenance() {
    if let Some(endpoint) = std::env::var_os(CLIENT) {
        connect_child(endpoint.to_str().unwrap());
        return;
    }
    if std::env::var_os(SERVER).is_some() {
        server();
        return;
    }
    let base = std::env::var_os(ROOT).map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    let at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let directory = base.join(format!("peer-{}-{at}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let result = std::panic::catch_unwind(|| wait(&mut child(SERVER, "1", &directory)));
    std::fs::remove_dir_all(&directory).unwrap();
    if let Err(failure) = result {
        std::panic::resume_unwind(failure);
    }
}

#[cfg(unix)]
#[test]
fn abort_ends_the_client_connection_while_a_reader_clone_is_still_held() {
    use std::io::Read;
    use std::os::unix::net::UnixStream;
    let (server, mut client) = UnixStream::pair().unwrap();
    client.set_read_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
    let reader = server.try_clone().unwrap();
    super::abort_unix(&server);
    assert_eq!(client.read(&mut [0]).unwrap(), 0);
    drop(reader);
}
