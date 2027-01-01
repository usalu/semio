from pathlib import Path
import json
import os
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).parent
editor = next(Path("✏️s").glob("**/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"))
job = next(editor.glob("**/🪺️nest/🏃️job/🦀️.rs")).read_text()
fixture = json.loads((editor / "🧪️tests/🧫️fixtures/sheet-fill-publication.json").read_text())
count, chunks, limit = (fixture[key] for key in ("copies", "minimumChunks", "eventLimit"))

def item(name):
    offset = job.index(f"fn {name}(") if f"fn {name}(" in job else job.index(f"fn {name}<")
    return job[offset:job.index("\n}", offset) + 2]

functions = "\n".join(item(name) for name in (
    "bounded_operation_chunk", "sheet_fill_operations", "sheet_fill_conflicts", "chunk_run_payload"
))
rust = '''
use std::collections::VecDeque;

const OPERATION_BYTES_MAX: usize = LIMIT;
const TOOL_RUN_PAYLOAD_CHUNK_BYTES: usize = 512;

#[derive(Clone, PartialEq)]
enum CopyState2d { Waiting, Placed { placement: Placement } }
#[derive(Clone, PartialEq)]
struct Placement { copy: u32, pinned: bool }
impl Placement { fn key(&self) -> u32 { self.copy } }
#[derive(Clone)]
struct Change { key: u32, expected: CopyState2d, replacement: CopyState2d }
#[derive(Clone)]
struct Batch { changes: Vec<Change>, packing_source: Option<String> }
#[derive(Clone)]
enum Nest2dMutation { ChangeCopyStates(Batch), Unrelated }
struct Rules { linear: Option<()>, seed: u32 }
struct Nest2dSnapshot { rules: Rules, capacity: u32 }

fn copy_state_batch(_: &Nest2dSnapshot, changes: Vec<Change>) -> Batch {
    Batch { changes, packing_source: None }
}
fn packing_source(head: &Nest2dSnapshot) -> String { head.rules.seed.to_string() }

impl Nest2dMutation {
    fn encode_op(&self) -> Result<Vec<u8>, ()> {
        let Self::ChangeCopyStates(batch) = self else { return Err(()); };
        let mut bytes = vec![batch.packing_source.as_deref().map_or(0, |source| source.parse::<u8>().unwrap())];
        for change in &batch.changes {
            let at = bytes.len();
            bytes.extend_from_slice(&change.key.to_le_bytes());
            bytes.resize(at + 151, 0);
        }
        Ok(bytes)
    }
}

mod protocol {
    use super::*;
    pub enum MutationAdmission { Admitted(()), Refused }
    impl MutationAdmission { pub(super) fn admit(self) -> Self { self } }
    pub struct ColdMutation;
    impl ColdMutation {
        pub(super) fn diff(operation: &Nest2dMutation, head: &Nest2dSnapshot) -> MutationAdmission {
            match operation {
                Nest2dMutation::ChangeCopyStates(batch) if batch.changes.iter().all(|change| change.key < head.capacity) => MutationAdmission::Admitted(()),
                _ => MutationAdmission::Refused,
            }
        }
    }
}

enum ToolRunPayloadUpdate {
    Replace,
    Range { publication: u64, total_bytes: u64, offset: u64, chunk_bytes: u32, final_chunk: bool },
}

fn change(copy: u32) -> Change {
    Change { key: copy, expected: CopyState2d::Waiting, replacement: CopyState2d::Placed { placement: Placement { copy, pinned: false } } }
}

fn main() {
    let count = COUNT;
    let mut head = Nest2dSnapshot { rules: Rules { linear: None, seed: 42 }, capacity: count };
    let batch = Batch { changes: (0..count).map(change).collect(), packing_source: Some(packing_source(&head)) };
    assert!(sheet_fill_operations(&head, vec![Nest2dMutation::Unrelated]).is_err());
    assert!(sheet_fill_operations(&head, vec![Nest2dMutation::ChangeCopyStates(batch.clone()), Nest2dMutation::Unrelated]).is_err());
    let bytes = sheet_fill_operations(&head, vec![Nest2dMutation::ChangeCopyStates(batch)]).unwrap();
    assert!(bytes.len() >= CHUNKS);
    let mut ops = Vec::new();
    for (index, encoded) in bytes.iter().enumerate() {
        assert!(encoded.len() <= OPERATION_BYTES_MAX);
        assert_eq!(encoded[0] != 0, index == 0);
        let source = (encoded[0] != 0).then(|| encoded[0].to_string());
        let changes = encoded[1..].chunks_exact(151).map(|row| change(u32::from_le_bytes(row[..4].try_into().unwrap()))).collect::<Vec<_>>();
        let mut line = format!("{} {}", encoded[0], encoded.len());
        for change in &changes { line.push_str(&format!(" {}", change.key)); }
        println!("{line}");
        ops.push(Nest2dMutation::ChangeCopyStates(Batch { changes, packing_source: source }));
    }
    assert!(!sheet_fill_conflicts(&head, &ops));
    head.rules.seed += 1;
    assert!(sheet_fill_conflicts(&head, &ops));
    head.rules.seed -= 1;
    ops.swap(0, 1);
    assert!(sheet_fill_conflicts(&head, &ops));
    ops.swap(0, 1);
    ops.push(ops[1].clone());
    assert!(sheet_fill_conflicts(&head, &ops));
    ops.pop();
    head.capacity -= 1;
    assert!(sheet_fill_conflicts(&head, &ops));

    let mut publications = 0;
    let candidate = vec![7; 1200];
    let mut restored = Vec::new();
    for (update, bytes) in chunk_run_payload(&mut publications, candidate.clone()) {
        let ToolRunPayloadUpdate::Range { publication, total_bytes, offset, chunk_bytes, final_chunk } = update else { panic!() };
        assert_eq!(publication, 1);
        assert_eq!(total_bytes, candidate.len() as u64);
        assert_eq!(offset, restored.len() as u64);
        assert_eq!(chunk_bytes, TOOL_RUN_PAYLOAD_CHUNK_BYTES as u32);
        restored.extend(bytes);
        assert_eq!(final_chunk, restored.len() == candidate.len());
    }
    assert_eq!(restored, candidate);
    let short = chunk_run_payload(&mut publications, vec![2]);
    assert!(matches!(short[0], (ToolRunPayloadUpdate::Replace, _)));
}
'''.replace("LIMIT", str(limit)).replace("CHUNKS", str(chunks)).replace("COUNT", str(count))
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="sheet-fill-", dir=generated) as scratch:
    source = Path(scratch) / "check.rs"
    binary = Path(scratch) / ("check.exe" if os.name == "nt" else "check")
    source.write_text(rust + functions)
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2024", str(source), "-o", str(binary)], check=True)
    records = subprocess.check_output([str(binary.resolve())], text=True).splitlines()

with sqlite3.connect(":memory:") as db:
    db.executescript("create table batches (i integer primary key, source integer, size integer); create table copies (copy integer primary key);")
    for index, record in enumerate(records):
        source, size, *copies = map(int, record.split())
        db.execute("insert into batches values (?, ?, ?)", (index, source, size))
        db.executemany("insert into copies values (?)", ((copy,) for copy in copies))
    assert db.execute("select min(copy), max(copy), count(*) from copies").fetchone() == (0, count - 1, count)
    assert db.execute("select min(i), count(*) from batches where source != 0").fetchone() == (0, 1)
    maximum, batches = db.execute("select max(size), count(*) from batches").fetchone()
    assert maximum <= limit and batches >= chunks

print("Sheet fill operation guards, chunk boundaries, stale and duplicate rejection, and complete preview reassembly passed; independent SQLite coverage and guard oracle passed.")
