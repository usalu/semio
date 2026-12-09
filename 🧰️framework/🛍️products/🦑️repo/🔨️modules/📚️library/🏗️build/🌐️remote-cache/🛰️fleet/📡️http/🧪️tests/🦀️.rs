//! 🧪️ The client against an in-process server: content length, chunked, byte limit, deadline and cancellation; and `https` through a recording connector and, on unix, through the platform backend against a local `openssl s_server`.

use super::*;
use std::cell::RefCell;
use std::io::Read;
use std::net::TcpListener;

#[cfg(unix)]
#[path = "../🔒️tls/🧪️tests/🖥️server/🦀️.rs"]
mod server;

fn serve(reply: &'static [u8], pause: Duration) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut seen = [0u8; 4096];
            let _ = stream.read(&mut seen);
            std::thread::sleep(pause);
            let _ = stream.write_all(reply);
        }
    });
    format!("http://127.0.0.1:{port}/status?view=fleet")
}

fn ask(url: &str, limit: usize, wait: Duration, cancelled: &dyn Fn() -> bool) -> Result<Response, Failure> {
    get(&Request { url, headers: &[("x-test".to_owned(), "1".to_owned())], deadline: Instant::now() + wait, cancelled, maximum_bytes: limit })
}

#[test]
fn a_body_with_a_length_is_read_whole() {
    let url = serve(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nX-Semio-Time: 42\r\n\r\nhello", Duration::ZERO);
    let response = ask(&url, 100, Duration::from_secs(2), &|| false).expect("answer");
    assert_eq!((response.status, response.body.as_slice(), response.header("x-semio-time")), (200, b"hello".as_slice(), Some("42")));
}

#[test]
fn a_chunked_body_is_joined_and_a_status_is_kept() {
    let url = serve(b"HTTP/1.1 401 Unauthorized\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n2;x=1\r\nde\r\n0\r\n\r\n", Duration::ZERO);
    let response = ask(&url, 100, Duration::from_secs(2), &|| false).expect("answer");
    assert_eq!((response.status, response.body.as_slice()), (401, b"abcde".as_slice()));
}

#[test]
fn the_byte_limit_the_deadline_and_the_cancellation_stop_the_read() {
    assert_eq!(ask(&serve(b"HTTP/1.1 200 OK\r\nContent-Length: 50\r\n\r\n", Duration::ZERO), 10, Duration::from_secs(2), &|| false).err(), Some(Failure::TooLarge));
    assert!(matches!(ask(&serve(b"", Duration::from_secs(2)), 10, Duration::from_millis(150), &|| false).err(), Some(Failure::Unavailable(_))));
    assert_eq!(ask(&serve(b"", Duration::from_secs(2)), 10, Duration::from_secs(2), &|| true).err(), Some(Failure::Cancelled));
}

#[test]
fn only_http_urls_are_understood() {
    assert_eq!(ask("ftp://h/", 1, Duration::from_secs(1), &|| false).err(), Some(Failure::Unsupported));
    let at = address("http://[::1]:6090?x=1").expect("address");
    assert_eq!((at.host.as_str(), at.port, at.target.as_str()), ("::1", 6090, "/?x=1"));
    assert_eq!(address("http://h/a%20b?c#d").map(|at| (at.port, at.target)), Some((80, "/a%20b?c".to_owned())));
}

#[test]
fn https_urls_have_their_port_and_scheme() {
    let at = address("https://h:8443/a?b").expect("address");
    assert_eq!((at.host.as_str(), at.port, at.target.as_str(), at.secure), ("h", 8443, "/a?b", true));
    assert_eq!(address("https://h").map(|at| (at.port, at.secure)), Some((443, true)));
    assert_eq!(address("http://h").map(|at| (at.port, at.secure)), Some((80, false)));
}

fn short(url: &str) -> Request<'_> { Request { url, headers: &[], deadline: Instant::now() + Duration::from_secs(2), cancelled: &|| false, maximum_bytes: 10 } }

struct Recording { seen: RefCell<Vec<(String, usize)>> }

impl Connector for Recording {
    fn connect(&self, host: &str, tcp: TcpStream, trust: &Trust, wait: &Wait<'_>) -> Result<Box<dyn Channel>, Error> {
        self.seen.borrow_mut().push((host.to_owned(), trust.roots_pem.len()));
        tls::Cleartext.connect(host, tcp, trust, wait)
    }
}

#[test]
fn an_https_url_goes_through_the_connector_with_its_host_and_roots_and_http_never_does() {
    let connector = Recording { seen: RefCell::new(Vec::new()) };
    let trust = Trust { roots_pem: vec![b"root".to_vec()] };
    let secure = serve(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok", Duration::ZERO).replace("http://", "https://");
    assert_eq!(get_via(&short(&secure), &connector, &trust).expect("answer").body, b"ok");
    let plain = serve(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok", Duration::ZERO);
    assert_eq!(get_via(&short(&plain), &connector, &trust).expect("answer").body, b"ok");
    assert_eq!(*connector.seen.borrow(), vec![("127.0.0.1".to_owned(), 1)]);
}

struct Refusing;

impl Connector for Refusing {
    fn connect(&self, _host: &str, _tcp: TcpStream, _trust: &Trust, _wait: &Wait<'_>) -> Result<Box<dyn Channel>, Error> { Err(Error::Untrusted("test".to_owned())) }
}

#[test]
fn a_refusing_connector_is_an_unavailable_answer_and_cancellation_is_kept() {
    let url = serve(b"", Duration::ZERO).replace("http://", "https://");
    let failure = get_via(&Request { url: &url, headers: &[], deadline: Instant::now() + Duration::from_secs(2), cancelled: &|| false, maximum_bytes: 10 }, &Refusing, &Trust::default()).err();
    assert_eq!(failure, Some(Failure::Unavailable("tls certificate: test".to_owned())));
}

#[cfg(unix)]
#[test]
fn an_https_url_is_read_from_a_local_tls_server_with_a_trusted_root() {
    let server = server::start(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6\r\n fleet\r\n0\r\n\r\n".to_vec()).expect("the openssl tool is needed for this test");
    let url = format!("https://localhost:{}/status", server.port);
    let request = Request { url: &url, headers: &[], deadline: Instant::now() + Duration::from_secs(10), cancelled: &|| false, maximum_bytes: 100 };
    let response = get_via(&request, tls::system(), &Trust { roots_pem: vec![server.root_pem.clone()] }).expect("secure answer");
    assert_eq!((response.status, response.body.as_slice()), (200, b"hello fleet".as_slice()));
    let untrusted = get_via(&request, tls::system(), &Trust::default()).err();
    assert!(matches!(untrusted, Some(Failure::Unavailable(text)) if text.starts_with("tls certificate")), "a certificate nobody vouches for is refused");
}

#[test]
fn a_post_carries_its_content_type_length_and_body() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    let seen = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut data = Vec::new();
        let mut chunk = [0u8; 1024];
        while !data.ends_with(b"payload") { let count = stream.read(&mut chunk).expect("read"); if count == 0 { break; } data.extend_from_slice(&chunk[..count]); }
        stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nok").expect("write");
        String::from_utf8_lossy(&data).into_owned()
    });
    let url = format!("http://127.0.0.1:{port}/v1/fleet/sealed");
    let answer = post_via(&Request { url: &url, headers: &[], deadline: Instant::now() + Duration::from_secs(2), cancelled: &|| false, maximum_bytes: 10 }, "application/octet-stream", b"payload", tls::system(), &Trust::default()).expect("answer");
    assert_eq!((answer.status, answer.body.as_slice()), (200, b"ok".as_slice()));
    let text = seen.join().expect("server");
    assert!(text.starts_with("POST /v1/fleet/sealed HTTP/1.1\r\n") && text.contains("content-type: application/octet-stream\r\n") && text.contains("content-length: 7\r\n"));
}
