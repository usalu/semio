//! 📝 Captures independently decoded child output in observed order.

use crate::{drive_tool, tool_streams};
use std::io;
use std::process::{Command, Stdio};
use std::sync::{Mutex, atomic::{AtomicBool, Ordering}};

pub struct Limits {
    pub bytes: usize,
    pub lines: usize,
}

#[derive(Default)]
struct Stream {
    open_line: bool,
    remaining: Vec<u8>,
}

#[derive(Default)]
struct Output {
    bytes: usize,
    lines: usize,
    text: String,
    refusal: Option<String>,
}

impl Stream {
    fn append(&mut self, bytes: &[u8], output: &mut Output, limits: &Limits, source: &str, program: &str, overflow: &AtomicBool) {
        if overflow.load(Ordering::Acquire) { return; }
        output.bytes += bytes.len();
        for byte in bytes {
            output.lines += usize::from(!self.open_line);
            self.open_line = *byte != b'\n';
        }
        if output.bytes > limits.bytes || output.lines > limits.lines {
            output.refusal = Some(format!("Owned data capture output limit exceeded: {program} {source} {}/{} bytes {}/{} lines", output.bytes, limits.bytes, output.lines, limits.lines));
            overflow.store(true, Ordering::Release);
            return;
        }
        self.remaining.extend_from_slice(bytes);
        let mut pending = self.remaining.as_slice();
        loop {
            match std::str::from_utf8(pending) {
                Ok(text) => { output.text.push_str(text); pending = &[]; break; }
                Err(error) => {
                    let end = error.valid_up_to();
                    output.text.push_str(std::str::from_utf8(&pending[..end]).expect("validated UTF-8 prefix"));
                    pending = &pending[end..];
                    let Some(invalid) = error.error_len() else { break; };
                    output.text.push('�');
                    pending = &pending[invalid..];
                }
            }
        }
        let length = pending.len();
        self.remaining.drain(..self.remaining.len() - length);
    }

    fn finish(&self, output: &mut Output) {
        if !self.remaining.is_empty() && output.refusal.is_none() { output.text.push('�'); }
    }
}

pub struct CapturedText {
    pub output: String,
    pub refusal: Option<String>,
    pub exit: Option<i32>,
    pub child_signal: Option<i32>,
}

/// 📥 Captures bounded UTF-8 text from both pipes while settling the owned process tree.
pub fn capture(mut command: Command, limits: Limits, cancelled: &(dyn Fn() -> bool + Sync)) -> io::Result<CapturedText> {
    let overflow = AtomicBool::new(false);
    let stopped = || cancelled() || overflow.load(Ordering::Acquire);
    let label = command.get_program().to_string_lossy();
    let length = label.encode_utf16().count();
    let suffix = label.encode_utf16().skip(length.saturating_sub(256)).collect::<Vec<_>>();
    let label = String::from_utf16_lossy(&suffix);
    let output = Mutex::new(Output::default());
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let completion = drive_tool(&mut command, None, Some(&stopped), || {}, |mut child, release| {
        let stdout = child.stdout.take().expect("piped output");
        let stderr = child.stderr.take().expect("piped diagnostics");
        let exited = AtomicBool::new(false);
        let collect = |state: &mut Stream, bytes: &[u8], source| {
            state.append(bytes, &mut output.lock().expect("capture output"), &limits, source, &label, &overflow);
        };
        std::thread::scope(|scope| {
            let out = scope.spawn(|| {
                let mut stream = Stream::default();
                tool_streams::relay(stdout, io::sink(), &exited, |bytes| collect(&mut stream, bytes, "stdout"))?;
                stream.finish(&mut output.lock().expect("capture output"));
                Ok::<_, io::Error>(())
            });
            let err = scope.spawn(|| {
                let mut stream = Stream::default();
                tool_streams::relay(stderr, io::sink(), &exited, |bytes| collect(&mut stream, bytes, "stderr"))?;
                stream.finish(&mut output.lock().expect("capture output"));
                Ok::<_, io::Error>(())
            });
            let result = child.wait();
            exited.store(true, Ordering::Release);
            release();
            out.join().map_err(|_| io::Error::other("owned stdout relay failed"))??;
            err.join().map_err(|_| io::Error::other("owned stderr relay failed"))??;
            result
        })
    })?;
    if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
    let output = output.into_inner().expect("capture output");
    Ok(CapturedText { output: output.text, refusal: output.refusal, exit: completion.exit, child_signal: completion.child_signal })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn capture_matches_shared_utf8_and_bound_vectors() {
        let cases: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/capture-text.json")).unwrap();
        for case in cases {
            let limits = Limits { bytes: case["limit"][0].as_u64().unwrap() as usize, lines: case["limit"][1].as_u64().unwrap() as usize };
            let mut streams = [Stream::default(), Stream::default()];
            let mut output = Output::default();
            let overflow = AtomicBool::new(false);
            for chunk in case["chunks"].as_array().unwrap() {
                let stream = chunk[0].as_u64().unwrap() as usize;
                let bytes: Vec<u8> = serde_json::from_value(chunk[1].clone()).unwrap();
                streams[stream].append(&bytes, &mut output, &limits, ["stdout", "stderr"][stream], "go", &overflow);
            }
            for stream in streams { stream.finish(&mut output); }
            assert_eq!(output.text, case["output"].as_str().unwrap(), "{}", case["name"]);
            assert_eq!(output.refusal.is_some(), case["overflow"] == true, "{}", case["name"]);
            assert_eq!(serde_json::json!([output.bytes, output.lines]), case["counts"], "{}", case["name"]);
        }
    }
}
