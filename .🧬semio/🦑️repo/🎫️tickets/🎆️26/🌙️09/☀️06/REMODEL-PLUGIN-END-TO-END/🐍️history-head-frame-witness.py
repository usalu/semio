"""📇️ Runs the authored frame reader against independent layout and source-read vectors."""
import hashlib
import json
import sqlite3
import subprocess
import sys
from pathlib import Path


owner = Path(__file__).resolve().parent
modules = owner.parents[6] / "🧰️framework/🛍️products/💻️os/🔨️modules"
frames = (modules / "📡️spr/📜️history/🛬️decode/🗂️file/📚️frames/🦀️.rs").read_text()
ops = (modules / "🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs").read_text()
rows = json.loads((modules / "📡️spr/📜️history/🛬️decode/🗂️file/📚️frames/🧪️tests/🧫️history-head-frame.json").read_text())
vectors = []
with sqlite3.connect(":memory:") as db:
    for label, body, kind, flags, raw, truncated, expected_reads, next_offset in rows:
        reads, extent = db.execute("""
        with header AS (
          select 1 + (:body >= 128) + (:body >= 16384) as length,
                 1 + (:raw >= 128) + (:raw >= 16384) as raw_length
        )
        select case when :body < 2 or :truncated then length
               else length + 2 + (:flags & 1) * raw_length end,
               case when :body < 2 or :truncated then null
               else 32 + length + :body + 8 end from header
        """, {"body": body, "flags": flags, "raw": raw, "truncated": truncated}).fetchone()
        assert (reads, extent) == (expected_reads, next_offset), label
        next_rust = f"Some({extent})" if extent is not None else "None"
        vectors.append(f'("{label}", {body}, {kind}, {flags}, {raw}, {truncated}, {reads}, {next_rust})')
assert "pub fn history_frame_at" in frames, "RED: the retained reader does not expose reusable coordinate reading"
assert "struct ArchiveHeadFrameRead" in ops, "RED: DecodeHead does not consume paged frame metadata"
helpers = frames[frames.index("fn fault("):frames.index("impl RetainedHistorySourceFrames{")]
start = ops.index("struct ArchiveHeadFrameRead")
end = ops.index("/// 📇️ Checks the history head", start)
record = frames[frames.index("#[derive(Debug,PartialEq,Eq)]"):frames.index("#[derive(Clone,Copy,Debug,PartialEq,Eq)]")]
types = r"""
use std::cell::Cell;
#[derive(Clone, Copy)]
pub struct OriginalWireSourceIdentity { pub extent: usize }
pub trait RetainedWireByteSource {
    fn original_source_identity(&self) -> OriginalWireSourceIdentity;
    fn byte_at(&self, index: usize) -> Option<u8>;
}
#[derive(Debug)]
pub struct ValueError { effects: RetainedCloneProgress }
enum ValueRefusalKind { InvalidValue }
impl ValueError {
    fn literal(_: ValueRefusalKind, _: &'static str) -> Self { Self { effects: Default::default() } }
    fn with_retained_progress(mut self, effects: RetainedCloneProgress) -> Self { self.effects = effects; self }
}
struct RetainedCloneGrant { maximum_items: usize, maximum_depth: usize, maximum_copy_bytes: usize, maximum_capacity_bytes: usize, maximum_release_bytes: usize }
struct RetirementDemand { depth: usize, copy_bytes: usize, capacity_bytes: usize, release_bytes: usize }
pub struct HistoryReadLimits { frame_body_bytes: usize }
impl HistoryReadLimits { const DOCUMENT: Self = Self { frame_body_bytes: 32 * 1024 * 1024 }; }
mod protocol {
    pub use crate::{RetainedWireByteSource, OriginalWireSourceIdentity};
    pub mod codec { pub use crate::{HistoryReadLimits, OriginalWireSourceIdentity}; }
    pub const REC_HEAD: u8 = 70;
    pub mod history { pub use crate::{HISTORY_FRAME_METADATA_LIMIT, RetainedHistorySourceFrame, history_frame_at}; }
}
"""
test = r"""
struct Bytes(Vec<u8>, Cell<usize>);
impl RetainedWireByteSource for Bytes {
    fn original_source_identity(&self) -> OriginalWireSourceIdentity { OriginalWireSourceIdentity { extent: self.0.len() } }
    fn byte_at(&self, index: usize) -> Option<u8> {
        self.1.set(self.1.get().max(index));
        self.0.get(index).copied()
    }
}
fn scalar_bytes(mut value: usize, bytes: &mut Vec<u8>) {
    while value >= 128 { bytes.push((value as u8 & 127) | 128); value >>= 7; }
    bytes.push(value as u8);
}
fn coordinates() {
    for (name, body, kind, flags, raw, truncated, reads, next) in [VECTORS] {
        let mut bytes = vec![0; 32];
        scalar_bytes(body, &mut bytes);
        let body_start = bytes.len();
        bytes.extend([kind, flags]);
        if flags & 1 != 0 { scalar_bytes(raw, &mut bytes); }
        bytes.resize(body_start + body + 8 - truncated, 70);
        let source = Bytes(bytes, Cell::new(0));
        let (frame, copied_bytes) = read_archive_head_frame(&source, 32);
        assert_eq!(copied_bytes, reads, "{name}");
        assert_eq!(source.1.get() + 1, 32 + reads, "{name}: read the body or skipped header data");
        assert_eq!(frame.ok().map(|frame| (frame.kind(), frame.original_range().1)),
                   next.map(|offset| (kind, offset)), "{name}");
    }
}
"""
stage_start = ops.index("                if let Some((parent, position)) = active.paged_parent.as_ref().zip(active.head_probe_position)")
stage_end = ops.index("                active.head = verified_history_head", stage_start)
cancel_at = ops.index("                if cx.is_cancelled() || cx.should_yield() || grant.maximum_items == 0 {", ops.index("            ActiveDocumentArchiveLoadPhase::DecodeHead => {"))
cancel_end = ops.index("                if let Some(parent)", cancel_at)
stage_hunk = ops[cancel_at:cancel_end] + ops[stage_start:stage_end]
control = r"""
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetainedCloneProgress { copied_items: usize, copied_bytes: usize }
struct PageOwner<'a>(Option<&'a Bytes>);
impl PageOwner<'_> {
    fn spr(&self) -> Option<&dyn RetainedWireByteSource> {
        self.0.map(|source| source as &dyn RetainedWireByteSource)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveDocumentArchiveLoadPhase { DecodeHead, HydrateParent }
struct Active<'a> {
    paged_parent: Option<PageOwner<'a>>,
    head_probe_position: Option<usize>,
    phase: ActiveDocumentArchiveLoadPhase,
}
struct Context { cancelled: bool, yielded: bool, copied: usize, fuel: usize }
impl Context {
    fn is_cancelled(&self) -> bool { self.cancelled }
    fn should_yield(&self) -> bool { self.yielded }
    fn consume_retained(&mut self, step: RetainedCloneProgress) -> Result<(), ValueError> {
        self.copied += step.copied_bytes;
        Ok(())
    }
    fn consume_fuel(&mut self, fuel: usize) { self.fuel += fuel; }
}
fn plugin_retirement_fault(error: ValueError) -> ValueError { error }
#[derive(Debug, PartialEq, Eq)]
enum PluginLifecycleStep { Progress(RetainedCloneProgress), OriginalHeadDecode }

fn step(active: &mut Active<'_>, grant: RetainedCloneGrant, cx: &mut Context) -> Result<PluginLifecycleStep, ValueError> {
    let empty = RetainedCloneProgress::default();
    let missing = |message| ValueError::literal(ValueRefusalKind::InvalidValue, message);
    EXACT_STAGE
    Ok(PluginLifecycleStep::OriginalHeadDecode)
}

fn grant(bytes: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, maximum_copy_bytes: bytes,
        maximum_capacity_bytes: 0, maximum_release_bytes: 0 }
}

fn input(kinds: &[u8]) -> Bytes {
    let mut bytes = vec![0; 32];
    for kind in kinds { bytes.extend([3, *kind, 0, 70, 0, 0, 0, 0, 0, 0, 0, 0]); }
    Bytes(bytes, Cell::new(0))
}

fn active(source: &Bytes) -> Active<'_> {
    Active { paged_parent: Some(PageOwner(Some(source))), head_probe_position: Some(32),
        phase: ActiveDocumentArchiveLoadPhase::DecodeHead }
}

fn admissions() {
    let source = input(&[16, 16]);
    let mut owner = active(&source);
    let mut cx = Context { cancelled: true, yielded: false, copied: 0, fuel: 0 };
    assert_eq!(step(&mut owner, grant(22), &mut cx).unwrap(), PluginLifecycleStep::Progress(Default::default()));
    cx.cancelled = false;
    cx.yielded = true;
    assert_eq!(step(&mut owner, grant(22), &mut cx).unwrap(), PluginLifecycleStep::Progress(Default::default()));
    cx.yielded = false;
    assert_eq!(step(&mut owner, grant(21), &mut cx).unwrap(), PluginLifecycleStep::Progress(Default::default()));
    let mut shallow = grant(22);
    shallow.maximum_depth = 0;
    assert_eq!(step(&mut owner, shallow, &mut cx).unwrap(), PluginLifecycleStep::Progress(Default::default()));
    let mut empty = grant(22);
    empty.maximum_items = 0;
    assert_eq!(step(&mut owner, empty, &mut cx).unwrap(), PluginLifecycleStep::Progress(Default::default()));
    assert_eq!(owner.head_probe_position, Some(32));
    assert_eq!(owner.phase, ActiveDocumentArchiveLoadPhase::DecodeHead);
    assert_eq!((cx.copied, cx.fuel, source.1.get()), (0, 0, 0));
    assert_eq!(
        step(&mut owner, grant(22), &mut cx).unwrap(),
        PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: 3 })
    );
    assert_eq!(owner.head_probe_position, Some(44));
    assert_eq!(owner.phase, ActiveDocumentArchiveLoadPhase::DecodeHead);
    step(&mut owner, grant(22), &mut cx).unwrap();
    assert_eq!(owner.phase, ActiveDocumentArchiveLoadPhase::HydrateParent);
    assert_eq!(owner.head_probe_position, None);
    assert_eq!((cx.copied, cx.fuel), (6, 2));
}
fn headed_and_invalid() {
    let source = input(&[70, 16]);
    let mut owner = active(&source);
    let mut cx = Context { cancelled: false, yielded: false, copied: 0, fuel: 0 };
    step(&mut owner, grant(22), &mut cx).unwrap();
    assert_eq!(owner.head_probe_position, None);
    assert_eq!(owner.phase, ActiveDocumentArchiveLoadPhase::DecodeHead);
    assert_eq!(step(&mut owner, grant(22), &mut cx).unwrap(), PluginLifecycleStep::OriginalHeadDecode);
    assert_eq!((cx.copied, cx.fuel), (3, 1));
    let broken = Bytes(vec![0; 33], Cell::new(0));
    let mut owner = active(&broken);
    let failure = step(&mut owner, grant(22), &mut cx).unwrap_err();
    assert_eq!(failure.effects, RetainedCloneProgress { copied_items: 1, copied_bytes: 1 });
    assert_eq!(owner.head_probe_position, Some(32));
    assert_eq!(owner.phase, ActiveDocumentArchiveLoadPhase::DecodeHead);
}

struct BorrowedBytes<'a>(&'a [u8]);
impl RetainedWireByteSource for BorrowedBytes<'_> {
    fn original_source_identity(&self) -> OriginalWireSourceIdentity { OriginalWireSourceIdentity { extent: self.0.len() } }
    fn byte_at(&self, index: usize) -> Option<u8> { self.0.get(index).copied() }
}

fn captured_archive(path: &str, start: usize, extent: usize) {
    let archive = std::fs::read(path).unwrap();
    let source = BorrowedBytes(&archive[start..start + extent]);
    let (mut position, mut count, mut copied, mut heads) = (32, 0, 0, 0);
    while position < extent {
        let (frame, read) = read_archive_head_frame(&source, position);
        let frame = frame.unwrap();
        position = frame.original_range().1;
        heads += usize::from(frame.kind() == protocol::REC_HEAD);
        copied += read;
        count += 1;
    }
    assert_eq!(position, extent);
    println!("Captured SPR: {count} frames, {heads} heads, {copied} frame header bytes read out of {extent}");
}

fn main() {
    coordinates();
    admissions();
    headed_and_invalid();
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [path, start, extent] = args.as_slice() {
        captured_archive(path, start.parse().unwrap(), extent.parse().unwrap());
    }
}
""".replace("EXACT_STAGE", stage_hunk)
output = owner / "🗑️generated/28/history-frame"
output.mkdir(parents=True, exist_ok=True)
rust = output / "frame.rs"
binary = output / ("frame.exe" if sys.platform == "win32" else "frame")
rust.write_text(types + record + helpers + ops[start:end] + test.replace("VECTORS", ",\n".join(vectors)) + control)
compiler = Path(sys.argv[1]).resolve(strict=True)
subprocess.run([str(compiler), "--edition=2024", "-Awarnings", str(rust), "-o", str(binary)], check=True, timeout=12)
arguments = [str(binary)]
if len(sys.argv) > 2:
    captured = Path(sys.argv[2]).resolve(strict=True)
    data = captured.read_bytes()
    assert hashlib.sha256(data).hexdigest() == "9abce65340695b128b190268a78b306e9a8340298fe58e6a1326cf94b85ba912"
    assert len(data) == 8349011 and data[0] == 1

    def extent_at(index):
        value = 0
        for position in range(10):
            byte = data[index + position]
            value |= (byte & 127) << (7 * position)
            if byte < 128:
                return index + position + 1, value
        raise ValueError("unbounded fixture field")

    pack_start, pack_bytes = extent_at(1)
    spr_start, spr_bytes = extent_at(pack_start + pack_bytes)
    members_start, members_count = extent_at(spr_start + spr_bytes)
    assert members_count == 0 and members_start == len(data)
    arguments.extend([str(captured), str(spr_start), str(spr_bytes)])
subprocess.run(arguments, check=True, timeout=12)
print(f"{len(rows)} exact frame offsets and actual byte-read counts agreed with SQLite. The exact staging branch passed grant, cancel, headless, headed and malformed cases.")
