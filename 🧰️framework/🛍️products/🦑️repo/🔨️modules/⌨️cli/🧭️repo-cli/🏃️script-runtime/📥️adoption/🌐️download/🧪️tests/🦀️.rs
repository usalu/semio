//! 🧪️ Covers the existing launcher source policy and real, bounded loopback transfers.
use super::*;
use std::io::Write;
use std::net::{TcpListener, TcpStream};

#[test]
fn matches_the_shared_url_cases() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows {
        let url = row["url"].as_str().unwrap();
        let actual = target(url);
        assert_eq!(actual.is_some(), row["accepted"], "{url}");
        assert_eq!(actual.unwrap_or_default(), row["local"], "{url}");
    }
    assert_eq!(display("https://user:token@example.test/archive?secret"), "https://example.test/archive");
}

fn send(mut connection: TcpStream, response: &str) {
    connection.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let mut buffer = [0; 1024];
    let _ = connection.read(&mut buffer).unwrap();
    connection.write_all(response.as_bytes()).unwrap();
}

#[test]
fn follows_loopback_redirects_and_refuses_other_cleartext_hops() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        for response in [
            "HTTP/1.1 302 Found\r\nLocation: /asset\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            "HTTP/1.1 200 OK\r\nContent-Length: 7\r\nConnection: close\r\n\r\narchive",
            "HTTP/1.1 302 Found\r\nLocation: http://example.test/asset\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        ] {
            let (connection, _) = listener.accept().unwrap();
            send(connection, response);
        }
    });
    assert_eq!(fetch(&format!("{url}/redirect"), 7, || false, |_| {}).unwrap(), b"archive");
    let refusal = fetch(&format!("{url}/foreign"), 7, || false, |_| {}).unwrap_err();
    assert!(matches!(refusal, Failure::Redirect(url) if url == "http://example.test/asset"));
    server.join().unwrap();
}

#[test]
fn a_chunked_body_can_never_exceed_its_pin() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/oversized", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (connection, _) = listener.accept().unwrap();
        send(connection, "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n8\r\n12345678\r\n0\r\n\r\n");
    });
    assert!(matches!(fetch(&url, 7, || false, |_| {}), Err(Failure::TooLarge)));
    server.join().unwrap();
}

#[test]
fn cancellation_does_not_wait_for_a_stalled_body() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/stall", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut connection, _) = listener.accept().unwrap();
        connection.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let _ = connection.read(&mut [0; 1024]);
        let _ = connection.read(&mut [0; 1024]);
    });
    let started = Instant::now();
    assert!(matches!(fetch(&url, 7, || started.elapsed() > Duration::from_millis(450), |_| {}), Err(Failure::Cancelled)));
    assert!(started.elapsed() < Duration::from_secs(2));
    server.join().unwrap();
}

#[cfg(unix)]
#[test]
fn the_python_bootstrap_port_reports_a_hop_without_following_it() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/origin", listener.local_addr().unwrap());
    let expected = url.replace("/origin", "/asset");
    let server = std::thread::spawn(move || {
        let (connection, _) = listener.accept().unwrap();
        send(connection, "HTTP/1.1 302 Found\r\nLocation: /asset\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    });
    let outcome = request(Port::Python, &url, true, 12, Instant::now() + Duration::from_secs(3), &mut || false, &mut |_| {});
    if matches!(outcome, Err(Failure::Unavailable)) { return; }
    let outcome = outcome.unwrap();
    assert_eq!(outcome.status, 302);
    assert_eq!(outcome.location, expected);
    assert!(outcome.body.is_empty());
    server.join().unwrap();
}
