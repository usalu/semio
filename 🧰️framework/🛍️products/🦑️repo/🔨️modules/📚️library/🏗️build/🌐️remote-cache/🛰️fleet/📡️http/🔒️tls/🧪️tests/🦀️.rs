//! 🧪️ The backends against a local `openssl s_server` with a self-made certificate: the handshake, the roots of `Trust`, the host name check, the deadline and the cancellation.

use super::*;
use std::net::TcpListener;
use std::time::Duration;

#[path = "🖥️server/🦀️.rs"]
mod server;

const RESPONSE: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello";

fn never() -> bool { false }

fn fetch(connector: &dyn Connector, host: &str, port: u16, trust: &Trust) -> Result<Vec<u8>, Error> {
    let tcp = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    let wait = Wait { deadline: Instant::now() + Duration::from_secs(10), cancelled: &never };
    let mut channel = connector.connect(host, tcp, trust, &wait)?;
    channel.write_all(b"GET / HTTP/1.1\r\nhost: localhost\r\n\r\n").expect("write");
    let mut seen = Vec::new();
    let mut chunk = [0u8; 1024];
    while !seen.ends_with(b"hello") {
        match channel.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => seen.extend_from_slice(&chunk[..count]),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => panic!("read: {error}"),
        }
        assert!(Instant::now() < wait.deadline, "the answer did not arrive");
    }
    Ok(seen)
}

fn trusted(server: &server::Server) -> Trust { Trust { roots_pem: vec![server.root_pem.clone()] } }

fn exercise(connector: &dyn Connector) {
    let Some(server) = server::start(RESPONSE.to_vec()) else { panic!("the openssl tool is needed for this test") };
    assert_eq!(fetch(connector, "localhost", server.port, &trusted(&server)).expect("secure answer"), RESPONSE);
    let other = server::start(RESPONSE.to_vec()).expect("second server");
    assert!(matches!(fetch(connector, "localhost", other.port, &Trust::default()), Err(Error::Untrusted(_))), "a certificate of nobody is not trusted");
    let third = server::start(RESPONSE.to_vec()).expect("third server");
    assert!(matches!(fetch(connector, "wrong.example", third.port, &trusted(&third)), Err(Error::Untrusted(_))), "a certificate for another host is not trusted");
}

#[test]
fn the_system_backend_trusts_an_added_root_and_checks_the_host() { exercise(system()); }

#[test]
fn the_dlopen_backend_trusts_an_added_root_and_checks_the_host() {
    let candidates = ["/usr/lib/libssl.48.dylib", "/usr/lib/libssl.46.dylib", "/usr/lib/libssl.35.dylib", "/opt/homebrew/lib/libssl.3.dylib", "/usr/local/lib/libssl.3.dylib", "libssl.so.3", "libssl.so.1.1"];
    let crypto = ["/usr/lib/libcrypto.48.dylib", "/usr/lib/libcrypto.46.dylib", "/usr/lib/libcrypto.35.dylib", "/opt/homebrew/lib/libcrypto.3.dylib", "/usr/local/lib/libcrypto.3.dylib", "libcrypto.so.3", "libcrypto.so.1.1"];
    match openssl::OpenSsl::load(&candidates, &crypto) {
        Ok(library) => exercise(&library.connector()),
        Err(reason) => eprintln!("skipped: no OpenSSL library to load ({reason})"),
    }
}

#[test]
fn the_deadline_and_the_cancellation_stop_a_handshake_with_a_silent_server() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    let hold = std::thread::spawn(move || listener.accept().map(|(stream, _)| { std::thread::sleep(Duration::from_secs(2)); stream }));
    let tcp = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    let started = Instant::now();
    let slow = Wait { deadline: Instant::now() + Duration::from_millis(300), cancelled: &never };
    assert!(matches!(system().connect("localhost", tcp, &Trust::default(), &slow), Err(Error::Deadline)));
    assert!(started.elapsed() < Duration::from_secs(2));
    let tcp = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    let flag = std::sync::atomic::AtomicBool::new(false);
    let cancelled = || flag.fetch_or(true, std::sync::atomic::Ordering::SeqCst);
    let wait = Wait { deadline: Instant::now() + Duration::from_secs(30), cancelled: &cancelled };
    assert!(matches!(system().connect("localhost", tcp, &Trust::default(), &wait), Err(Error::Cancelled)));
    drop(hold);
}

#[test]
fn certificates_are_cut_out_of_pem_text() {
    let pem = b"junk\n-----BEGIN CERTIFICATE-----\nAQID\nBAU=\n-----END CERTIFICATE-----\n-----BEGIN CERTIFICATE-----\nBgcI\n-----END CERTIFICATE-----\n";
    assert_eq!(certificates(pem), vec![vec![1, 2, 3, 4, 5], vec![6, 7, 8]]);
    assert!(certificates(b"-----BEGIN CERTIFICATE-----\n!!!\n-----END CERTIFICATE-----").is_empty());
}
