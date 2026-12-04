//! 📐 Measures committed MCP history and the exact serialized projection.
use semio_framework_repo_mcp::{EventInput, EventLog, sha256_hex};
use std::io::{self, BufRead, Write};

fn main() {
    let count = 128;
    let payload = format!("\"{}\"", "sample text ".repeat(16384));
    let event = EventInput::new("response.sent", "cpu", 1, payload);
    let log = EventLog::new(0, count);
    for _ in 0..count {
        log.commit(std::slice::from_ref(&event)).unwrap();
    }
    println!("committed");
    io::stdout().flush().unwrap();
    io::stdin().lock().lines().next().unwrap().unwrap();
    let snapshot = log.snapshot();
    println!("{} {}", snapshot.len(), sha256_hex(snapshot.as_bytes()));
}
