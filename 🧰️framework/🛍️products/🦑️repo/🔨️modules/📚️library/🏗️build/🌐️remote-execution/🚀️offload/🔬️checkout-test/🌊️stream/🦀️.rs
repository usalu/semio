//! 🌊️ Ordered live output for one selected worker operation.
use semio_framework_io_base64::base64_standard_decode;
use serde_json::{json, Value};
use std::io::{self, BufRead, Read, Write};
use std::sync::LazyLock;

const CONTRACT: &str = include_str!("🧬️session.json");
const POLICY: &str = include_str!("../🧬️schema/🔣️.json");
struct Limits {
    bytes: usize,
    chunks: u64,
}

static LIMITS: LazyLock<Limits> = LazyLock::new(|| {
    let policy: Value = serde_json::from_str(POLICY).expect("checkout stream policy");
    let stream = &policy["policy"]["stream"];
    Limits {
        bytes: stream["maximumChunkBytes"].as_u64().unwrap() as usize,
        chunks: stream["maximumChunks"].as_u64().unwrap(),
    }
});

fn chunk_bytes(data: &str) -> Option<Vec<u8>> {
    if let Ok(bytes) = base64_standard_decode(data) { return Some(bytes); }
    let body = data.trim_end_matches('=');
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    if data.len() - body.len() > 2 || !body.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/')) { return None; }
    let prefix = body.len() / 4 * 4;
    let mut bytes = base64_standard_decode(&body[..prefix]).ok()?;
    let tail: Vec<u8> = body.as_bytes()[prefix..].iter().map(|b| alphabet.iter().position(|v| v == b).unwrap() as u8).collect();
    if tail.len() >= 2 { bytes.push(tail[0] << 2 | tail[1] >> 4); }
    if tail.len() == 3 { bytes.push(tail[1] << 4 | tail[2] >> 2); }
    Some(bytes)
}

#[derive(Default)]
struct Stream {
    nonce: String,
    index: u64,
    offset: u64,
    ended: bool,
    pending: Vec<u8>,
    started: bool,
}

impl Stream {
    fn decode(&mut self, data: &[u8], final_piece: bool) -> String {
        self.pending.extend_from_slice(data);
        let mut rest = self.pending.as_slice();
        let mut text = String::new();
        loop {
            match std::str::from_utf8(rest) {
                Ok(valid) => { text.push_str(valid); rest = &[]; break; }
                Err(error) => {
                    let (valid, invalid) = rest.split_at(error.valid_up_to());
                    text.push_str(std::str::from_utf8(valid).unwrap());
                    match error.error_len() {
                        Some(n) => { text.push(char::REPLACEMENT_CHARACTER); rest = &invalid[n..]; }
                        None => {
                            if final_piece { text.push(char::REPLACEMENT_CHARACTER); rest = &[]; }
                            else { rest = invalid; }
                            break;
                        }
                    }
                }
            }
        }
        let keep = rest.len();
        self.pending.drain(..self.pending.len() - keep);
        if !self.started && !text.is_empty() {
            self.started = true;
            if text.starts_with('\u{feff}') { text.drain(..3); }
        }
        text
    }

    fn accept(&mut self, raw: &str) -> Option<Value> {
        if self.ended || self.index >= LIMITS.chunks || raw.len() > LIMITS.bytes * 2 { return None; }
        let chunk: Value = serde_json::from_str(raw).ok()?;
        let origin = chunk["origin"].as_str()?;
        if chunk.as_object()?.len() != 7 || chunk["version"].as_f64()? != 1.0
            || chunk["nonce"].as_str()? != self.nonce || chunk["index"].as_f64()? != self.index as f64
            || chunk["offset"].as_f64()? != self.offset as f64 || origin.is_empty() { return None; }
        let last = chunk["last"].as_bool()?;
        let data = chunk_bytes(chunk["data"].as_str()?)?;
        if data.len() > LIMITS.bytes { return None; }
        let text = self.decode(&data, false);
        self.offset += data.len() as u64;
        self.index += 1;
        self.ended = last || self.index == LIMITS.chunks;
        Some(json!({"accepted":true,"index":self.index,"offset":self.offset,"ended":self.ended,"text":text,"origin":origin,
            "checkpoint":{"pending":self.pending,"started":self.started}}))
    }
}

fn frame(reader: &mut impl BufRead, limit: usize) -> io::Result<Option<Value>> {
    let mut line = Vec::new();
    if reader.take(limit as u64 + 1).read_until(b'\n', &mut line)? == 0 { return Ok(None); }
    if line.len() > limit || line.last() != Some(&b'\n') { return Err(io::ErrorKind::InvalidData.into()); }
    serde_json::from_slice(&line).map(Some).map_err(Into::into)
}

fn reply(writer: &mut impl Write, value: &Value) -> io::Result<()> {
    serde_json::to_writer(&mut *writer, value)?;
    writer.write_all(b"\n")?;
    writer.flush()
}

fn run(mut reader: impl BufRead, mut writer: impl Write) -> io::Result<()> {
    let open = frame(&mut reader, 128)?.ok_or(io::ErrorKind::UnexpectedEof)?;
    let nonce = open["nonce"].as_str().filter(|v| v.len() == 32 && v.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    let nonce = nonce.filter(|_| open.as_object().is_some_and(|o| o.len() == 1)).ok_or(io::ErrorKind::InvalidData)?;
    let mut stream = Stream { nonce: nonce.to_owned(), ..Stream::default() };
    reply(&mut writer, &json!({"ready":true}))?;
    while let Some(value) = frame(&mut reader, LIMITS.bytes * 12 + 64)? {
        let result = value.as_object().filter(|o| o.len() == 1).and_then(|_| value["chunk"].as_str()).and_then(|raw| stream.accept(raw));
        let accepted = result.is_some();
        reply(&mut writer, &result.unwrap_or_else(|| json!({"accepted":false,"ended":true})))?;
        if !accepted || stream.ended { break; }
    }
    Ok(())
}

/// 🌊️ Serves a single bounded output session for the private fleet reader command.
pub fn try_run(args: &[std::ffi::OsString]) -> Option<i32> {
    if args.len() != 1 || args[0] != "--native-fleet-output-stream" { return None; }
    debug_assert_eq!(serde_json::from_str::<Value>(CONTRACT).unwrap()["argument"], "--native-fleet-output-stream");
    Some(if run(io::stdin().lock(), io::stdout().lock()).is_ok() { 0 } else { 2 })
}

#[cfg(test)]
#[test]
fn shared_output_stream_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🌊️stream/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut stream = Stream { nonce: fixture["nonce"].as_str().unwrap().to_owned(), ..Stream::default() };
        let mut text = String::new();
        for frame in case["frames"].as_array().unwrap() {
            let raw = frame["raw"].as_str().map(str::to_owned).unwrap_or_else(|| frame.to_string());
            let Some(answer) = stream.accept(&raw) else { break };
            text.push_str(answer["text"].as_str().unwrap());
        }
        let rest = chunk_bytes(case["rest"].as_str().unwrap()).unwrap();
        assert_eq!(json!({"streamed":text,"bytes":stream.offset,"remainder":stream.decode(&rest,true)}),case["expected"],"{}",case["name"]);
    }
}

#[cfg(test)]
#[test]
fn frame_bounds_and_terminal_response() {
    let nonce = "1".repeat(32);
    let open = json!({"nonce":nonce}).to_string();
    let mut replies = Vec::new();
    let feed = |request: &str, output: &mut Vec<u8>| run(request.as_bytes(), output);
    assert!(feed("{\"nonce\":\"bad\"}\n", &mut replies).is_err());
    assert!(replies.is_empty());
    let oversized = " ".repeat(LIMITS.bytes * 12 + 65);
    assert!(feed(&format!("{open}\n{oversized}\n"), &mut replies).is_err());
    assert_eq!(replies, b"{\"ready\":true}\n");
    replies.clear();
    feed(&format!("{open}\n{{}}\n{{}}\n"), &mut replies).unwrap();
    let answers: Vec<Value> = replies.split(|&v| v == b'\n').filter(|v| !v.is_empty()).map(|v| serde_json::from_slice(v).unwrap()).collect();
    assert_eq!(answers, vec![json!({"ready":true}),json!({"accepted":false,"ended":true})]);
}

#[cfg(test)]
#[test]
fn shared_output_stream_limits() {
    let corpus: Value = serde_json::from_str(include_str!("../🧪️tests/🌊️stream/🔣️limits.json")).unwrap();
    let nonce = "1".repeat(32);
    for case in corpus["cases"].as_array().unwrap() {
        let index = case["index"].as_u64().unwrap();
        let data = vec![b'x'; case["bytes"].as_u64().unwrap() as usize];
        let mut stream = Stream { nonce: nonce.clone(), index, ..Stream::default() };
        let request = json!({"version":1,"nonce":nonce,"index":index,"offset":0,"origin":"worker","last":false,
                             "data":semio_framework_io_base64::base64_standard_encode(&data)});
        let answer = stream.accept(&request.to_string());
        assert_eq!(json!(answer.is_some()),case["accepted"],"{case}");
        assert_eq!(answer.map_or(json!(true),|row| row["ended"].clone()),case["ended"],"{case}");
    }
}

#[cfg(test)]
#[test]
fn utf8_continuation_at_every_boundary() {
    let corpus: Value = serde_json::from_str(include_str!("../🧪️tests/🌊️stream/🔣️checkpoint.json")).unwrap();
    for message in corpus["messages"].as_array().unwrap() {
        let hex = message.as_str().unwrap();
        let data: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
        for marker in [b"".as_slice(), b"\xef\xbb\xbf".as_slice()] {
            let wire = [marker, &data].concat();
            let text = String::from_utf8_lossy(&wire);
            let expected = text.strip_prefix('\u{feff}').unwrap_or(&text);
            for split in 0..=wire.len() {
                let mut stream = Stream::default();
                let mut prefix = stream.decode(&wire[..split], false);
                assert!(stream.pending.len() <= 3);
                let mut restored = Stream { pending: stream.pending, started: stream.started, ..Stream::default() };
                prefix.push_str(&restored.decode(&wire[split..], true));
                assert_eq!(prefix,expected,"{hex} at {split}");
            }
        }
    }
}
