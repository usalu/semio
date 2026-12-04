//! 📨 Bounded resident reply frames and streamed command output.

use serde_json::Value;
use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant};
use std::sync::LazyLock;

static WAITS: LazyLock<(Duration, Duration)> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).expect("resident schema");
    let policy = &schema["definitions"]["Policy"]["const"];
    let milliseconds = |key: &str| Duration::from_millis(policy[key].as_u64().expect("resident timeout"));
    (milliseconds("requestAcceptanceMilliseconds"), milliseconds("cancelReplyMilliseconds"))
});

pub(super) enum Reply {
    Complete(i32),
    Busy,
    Lost,
    Unavailable(String),
}

pub(super) fn receive(
    mut reader: impl BufRead, mut stdout: impl Write, mut stderr: impl Write,
    languages: &[&str], mut on_poll: impl FnMut() -> io::Result<bool>, mut observed: impl FnMut(&[u8]),
) -> Reply {
    let mut started = false;
    let sent = Instant::now();
    let mut cancelled: Option<Instant> = None;
    let lost = |started, reason: &str| if started { Reply::Lost } else { Reply::Unavailable(reason.into()) };
    let mut line = Vec::new();
    loop {
        let now = Instant::now();
        match on_poll() {
            Ok(true) => { cancelled.get_or_insert(now); }
            Ok(false) => {}
            Err(_) => return if cancelled.is_some() { Reply::Complete(130) } else { lost(started, "closed") },
        }
        if let Some(at) = cancelled {
            if now.duration_since(at) >= WAITS.1 { return Reply::Complete(130); }
        } else if !started && now.duration_since(sent) >= WAITS.0 {
            return Reply::Lost;
        }
        let bytes = match reader.fill_buf() {
            Ok([]) => return if cancelled.is_some() { Reply::Complete(130) } else { lost(started, "closed") },
            Ok(bytes) => bytes,
            Err(error) if matches!(error.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => continue,
            Err(_) => return lost(started, "closed"),
        };
        let newline = bytes.iter().position(|byte| *byte == b'\n');
        let count = newline.unwrap_or(bytes.len());
        if line.len().saturating_add(count) > 16 << 20 { return lost(started, "protocol"); }
        line.extend_from_slice(&bytes[..count]);
        reader.consume(count + usize::from(newline.is_some()));
        if newline.is_none() { continue; }
        let Ok(frame) = serde_json::from_slice::<Value>(&line) else { return lost(started, "protocol"); };
        line.clear();
        if frame.get("id").is_some_and(|id| id.as_u64() != Some(1)) { continue; }
        if matches!(frame["t"].as_str(), Some("accepted" | "output" | "result")) && frame.get("id").is_none() {
            return lost(started, "protocol");
        }
        match frame["t"].as_str() {
            Some("accepted") => { started = true; observed(&[]); }
            Some("output") => {
                started = true;
                let output: &mut dyn Write = if frame["stream"] == "stderr" { &mut stderr } else { &mut stdout };
                let bytes;
                let data = if let Some(encoded) = frame["b64"].as_str().filter(|value| !value.is_empty()) {
                    let Ok(decoded) = semio_framework_io_base64::base64_standard_decode(encoded) else { return lost(true, "protocol"); };
                    bytes = decoded;
                    bytes.as_slice()
                } else { frame["text"].as_str().unwrap_or("").as_bytes() };
                observed(data);
                if output.write_all(data).and_then(|_| output.flush()).is_err() { return Reply::Complete(1); }
            }
            Some("result") => return match frame["exit"].as_i64().and_then(|n| i32::try_from(n).ok()) {
                Some(code) => Reply::Complete(code),
                None => lost(started, "protocol"),
            },
            Some("refused") => {
                if started { return lost(true, "protocol"); }
                if frame["retry"] == "fallback" { return Reply::Unavailable(frame["code"].as_str().unwrap_or("refused").into()); }
                let message = languages.iter().find_map(|language| frame["message"][*language].as_str().filter(|value| !value.is_empty()));
                if let Some(text) = message { let _ = writeln!(stderr, "{text}"); }
                return if frame["retry"] == "later" { Reply::Busy } else { Reply::Complete(1) };
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streams_preserve_raw_bytes_and_accepted_requests_never_repeat() {
        let cases: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/forwarding.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let input = row["wire"].as_str().unwrap().as_bytes();
            let (mut out, mut err) = (Vec::new(),Vec::new());
            let reply = receive(io::BufReader::with_capacity(3, input), &mut out, &mut err, &["de", "en"], || Ok(false), |_| {});
            let result = match reply { Reply::Complete(code) => serde_json::json!(code), Reply::Busy => "busy".into(), Reply::Lost => 70.into(), Reply::Unavailable(reason) => reason.into() };
            assert_eq!(result, row["result"], "{row}");
            assert_eq!(semio_framework_io_base64::base64_standard_encode(out), row["stdout"]);
            assert_eq!(String::from_utf8(err).unwrap(), row["stderr"]);
        }
    }
}
