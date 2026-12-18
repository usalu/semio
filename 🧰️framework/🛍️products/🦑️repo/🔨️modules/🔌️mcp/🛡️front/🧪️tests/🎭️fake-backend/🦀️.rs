//! 🎭️ A scriptable MCP backend for the front tests: environment decides how slowly it boots, whether it refuses to start and which generation it reports; the tools `echo`, `slow` and `die` decide how a call ends.

use semio_framework_repo_mcp_front::scan::{classify, decode_string, member, quote, Kind};
use std::io::{BufRead, Write};

fn main() {
    if let Some(file) = std::env::var_os("FAKE_FAIL_FILE").filter(|file| std::path::Path::new(file).exists()) {
        eprintln!("fake backend refuses to start: {}", file.to_string_lossy());
        std::process::exit(1);
    }
    if let Some(delay) = std::env::var("FAKE_START_DELAY_MS").ok().and_then(|value| value.parse().ok()) {
        std::thread::sleep(std::time::Duration::from_millis(delay));
    }
    let generation = std::env::var("FAKE_GENERATION").unwrap_or_else(|_| "g0".into());
    let identity = format!("pid={} generation={generation}", std::process::id());
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let message = classify(&line);
        if message.kind == Kind::Notification && message.method.as_deref() == Some("notifications/example") && std::env::var_os("FAKE_REPORT_NOTIFICATIONS").is_some() { let _ = writeln!(out, "{{\"jsonrpc\":\"2.0\",\"method\":\"notifications/fake/seen\"}}"); let _ = out.flush(); }
        if message.kind != Kind::Request { continue; }
        let id = message.id.unwrap_or("null");
        let method = message.method.clone().unwrap_or_default();
        let reply = match method.as_str() {
            "initialize" => format!("{{\"protocolVersion\":\"2025-06-18\",\"capabilities\":{{\"tools\":{{\"listChanged\":true}}}},\"serverInfo\":{{\"name\":\"fake\",\"version\":{}}}}}", quote(&generation)),
            "tools/list" => format!("{{\"tools\":[{{\"name\":\"echo\"}},{{\"name\":{}}}]}}", quote(&format!("tool-of-{generation}"))),
            "tools/call" => {
                let params = message.params.unwrap_or("{}");
                let name = member(params, "name").and_then(decode_string).unwrap_or_default();
                let milliseconds = member(params, "arguments").and_then(|arguments| member(arguments, "ms")).and_then(|value| value.parse().ok()).unwrap_or(0u64);
                match name.as_str() {
                    "die" => std::process::exit(7),
                    "slow" => { std::thread::sleep(std::time::Duration::from_millis(milliseconds)); format!("{{\"content\":[{{\"type\":\"text\",\"text\":{}}}]}}", quote(&identity)) }
                    _ => format!("{{\"content\":[{{\"type\":\"text\",\"text\":{}}}]}}", quote(&identity)),
                }
            }
            _ => "{}".to_owned(),
        };
        let _ = writeln!(out, "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{reply}}}");
        let _ = out.flush();
    }
}
