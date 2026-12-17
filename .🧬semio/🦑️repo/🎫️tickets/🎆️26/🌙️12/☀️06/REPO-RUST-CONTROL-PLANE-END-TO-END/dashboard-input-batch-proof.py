"""📦 Qualify the exact dashboard queue and input methods with retained host rustc and explicit transport doubles."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard")
connection = dashboard / "📎️connection/🦀️.rs"
fixture = connection.with_name("🧪️input-batch.tsv").resolve(strict=True)
source = connection.read_text()
wire = (dashboard / "🌀️daemon/✉️ipc/🦀️.rs").read_text()


def block(contents, head, indent=""):
    start = contents.index(head)
    first = contents[start:].splitlines()[0]
    if first.endswith("}"):
        return first
    end_word = "\n" + indent + "}"
    return contents[start:contents.index(end_word, start) + len(end_word)]


def constant(contents, name):
    return next(row for row in contents.splitlines() if row.startswith(name))


ready = source[source.index("#[derive(Default)]\npub struct Outbound"):source.index("/// 📣 What a view calls")]
queue_limit = constant(source, "const QUEUED_BYTES:")
methods = "\n".join(block(source, head, "    ") for head in (
    "    pub fn alive(",
    "    fn open_outbound(",
    "    fn queue(",
    "    pub fn input(",
))
drop = block(source, "impl Drop for Connection")
mounted = block(source, "    fn outbound_admits_an_entire_input_batch_or_preserves_the_queue(", "    ")
mounted = mounted.replace('include_str!("🧪️input-batch.tsv")', f"include_str!({json.dumps(str(fixture), ensure_ascii=False)})")
wire_source = "\n".join(constant(wire, name) for name in (
    "pub const KIND_INPUT:", "pub const MAX_FRAME_BYTES:", "pub const MAX_CHUNK_BYTES:",
)) + "\n" + "\n".join(block(wire, name) for name in (
    "fn frame_body_length(", "pub fn frame(", "pub fn chunk_frame(", "pub fn encode_output(",
))
models = r"""
use std::collections::VecDeque;
use std::sync::{Mutex, atomic::{AtomicBool, AtomicUsize, Ordering}};

#[derive(Default)]
struct Waker(AtomicUsize);
impl Waker {
    fn wake(&self) { self.0.fetch_add(1, Ordering::SeqCst); }
    fn count(&self) -> usize { self.0.load(Ordering::SeqCst) }
}

enum ClientMsg {
    Input { session_id: String, data: Vec<u8> },
    Detach {},
}
impl ClientMsg {
    fn validate(&self) -> std::io::Result<()> {
        if let Self::Input { session_id, data } = self {
            assert!(data.is_empty());
            if session_id.is_empty() { return Err(std::io::ErrorKind::InvalidInput.into()); }
        }
        Ok(())
    }
}

struct Connection {
    outbound: Mutex<Outbound>,
    alive: AtomicBool,
    waker: Waker,
}

fn fresh() -> Connection {
    Connection { outbound: Mutex::default(), alive: AtomicBool::new(true), waker: Waker::default() }
}
"""
wire_doubles = r"""
    pub fn control_frame(_: &super::ClientMsg) -> std::io::Result<Vec<u8>> { Ok(vec![101]) }
"""
law = r"""
#[test]
fn actual_input_admission_keeps_both_markers_and_wakes_once() {
    let mut connection = fresh();
    let session = "task";
    let mut paste = b"\x1b[200~".to_vec();
    paste.resize(ipc::MAX_CHUNK_BYTES + 50, b'x');
    paste.extend_from_slice(b"\x1b[201~");
    let framed: Vec<_> = paste.chunks(ipc::MAX_CHUNK_BYTES).map(|piece| ipc::chunk_frame(ipc::KIND_INPUT, session, piece).unwrap()).collect();
    let first = framed[0].len();
    let fill = QUEUED_BYTES - first;
    connection.outbound.lock().unwrap().push(vec![99; fill]);

    assert!(connection.input(session, &paste).is_err());
    assert_eq!(connection.waker.count(), 0);
    {
        let mut queue = connection.outbound.lock().unwrap();
        assert_eq!(queue.queued_bytes(), fill);
        assert_eq!(queue.pop().unwrap(), vec![99; fill]);
        assert!(queue.pop().is_none());
    }
    connection.input(session, &paste).unwrap();
    assert_eq!(connection.waker.count(), 1);
    let mut queue = connection.outbound.lock().unwrap();
    let mut received = Vec::new();
    for frame in framed {
        let actual = queue.pop().unwrap();
        assert_eq!(actual, frame);
        assert_eq!(u32::from_le_bytes(actual[..4].try_into().unwrap()) as usize, actual.len() - 4);
        assert_eq!(actual[4], ipc::KIND_INPUT);
        let id_len = u16::from_le_bytes(actual[5..7].try_into().unwrap()) as usize;
        assert_eq!(&actual[7..7 + id_len], session.as_bytes());
        received.extend_from_slice(&actual[7 + id_len..]);
    }
    assert_eq!(&received[..6], b"\x1b[200~");
    assert_eq!(&received[received.len() - 6..], b"\x1b[201~");
    assert_eq!(received, paste);
    assert!(queue.pop().is_none());
}

#[test]
fn closes_and_single_controls_keep_their_own_boundaries() {
    let mut connection = fresh();
    connection.queue(vec![1]).unwrap();
    connection.input("task", b"").unwrap();
    assert_eq!(connection.waker.count(), 1);
    connection.outbound.lock().unwrap().closing = true;
    assert!(connection.input("task", b"new input").is_err());
    assert!(connection.queue(vec![2]).is_err());
    assert_eq!(connection.waker.count(), 1);
    let mut queue = connection.outbound.lock().unwrap();
    assert_eq!(queue.pop(), Some(vec![1]));
    assert!(queue.pop().is_none());
}
"""
harness = "\n".join((models, queue_limit, ready, "mod ipc {" + wire_source + wire_doubles + "}", "impl Connection {" + methods + "}", drop, "#[test]\n" + mounted, law))
generated = ticket / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="input-admission-", dir=generated) as work:
    private = Path(work)
    exe = private / ("probe.exe" if os.name == "nt" else "probe")
    environment = {**os.environ, "TMPDIR": work, "TMP": work, "TEMP": work}
    compiler = Path(sys.argv[1]).resolve(strict=True)
    subprocess.run([compiler, "--test", "--edition=2021", "-o", exe, "-"], input=harness, text=True, env=environment, check=True)
    subprocess.run([exe, "--test-threads=1"], env=environment, check=True)
