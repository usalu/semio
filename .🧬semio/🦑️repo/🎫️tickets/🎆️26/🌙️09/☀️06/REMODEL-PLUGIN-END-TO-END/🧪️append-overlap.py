"""🧪 Runs the live Rust extent check against a SQLite union of retry and stored leaves."""
import argparse
import json
from pathlib import Path
import sqlite3
import subprocess

parser = argparse.ArgumentParser()
parser.add_argument("source", type=Path)
parser.add_argument("--expected-failure", action="store_true")
args = parser.parse_args()
ticket = Path(__file__).parent
generated = ticket / "🗑️generated/28/append-overlap"
generated.mkdir(parents=True, exist_ok=True)
cases = json.loads((ticket / "🧫️append-overlap.json").read_text())["cases"]
with sqlite3.connect(":memory:") as sql:
    for case in cases:
        sql.executescript("drop table if exists result; create table result (leaf integer primary key, bytes integer not null);")
        sql.executemany("insert into result values (?,4096)", ((index,) for index in range(case["stored"])))
        sql.executemany("insert or replace into result values (?,?)", enumerate(case["chunks"], case["first"]))
        admitted, = sql.execute("select count(*) <= ? and sum(bytes) <= ? from result", (case["maxChunks"], case["maxBytes"])).fetchone()
        assert bool(admitted) == case["accepted"], case["name"]

source = args.source.read_text()
start = source.index("    let stored_bytes: usize")
end = source.index("    let header = existing", start)
extent = source[start:end]
model = '''
#[derive(Clone)]
struct Leaf(Vec<u8>);
fn remodeling_durable_chunk(chunk: &Leaf) -> Option<&[u8]> { Some(&chunk.0) }
struct Kind(usize, usize);
impl Kind {
    fn max_chunks(&self) -> usize { self.0 }
    fn max_bytes(&self) -> usize { self.1 }
    fn wire(&self) -> &'static str { "fixture" }
}
struct Payload { chunks: Vec<Leaf>, kind: Kind, content_id: &'static str }
mod protocol {
    pub struct MutationOutcome;
    impl MutationOutcome {
        pub fn error(_: &str, _: String, _: ()) -> bool { false }
    }
}
#[allow(unused_variables)]
fn admitted(stored_count: usize, first: usize, chunks: &[usize], max_chunks: usize, max_bytes: usize) -> bool {
    let stored = vec![Leaf(vec![0; 4096]); stored_count];
    let payload = Payload { chunks: chunks.iter().map(|size| Leaf(vec![0; *size])).collect(), kind: Kind(max_chunks, max_bytes), content_id: "fixture" };
    let overlap = stored.len().saturating_sub(first).min(payload.chunks.len());
    let appended_bytes: usize = chunks.iter().sum();
    let target = ();
''' + extent + '''
    true
}
fn main() {
'''
for case in cases:
    chunks = ", ".join(str(size) for size in case["chunks"])
    values = (case["stored"], case["first"], chunks, case["maxChunks"], case["maxBytes"], str(case["accepted"]).lower(), json.dumps(case["name"]))
    model += "    assert_eq!(admitted(%d, %d, &[%s], %d, %d), %s, %s);\n" % values
model += "}\n"
harness = generated / "harness.rs"
harness.write_text(model)
compiler = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
binary = generated / "harness"
subprocess.run([compiler, "--edition=2024", "--crate-name", "append_overlap", "-o", binary, harness], check=True, timeout=15)
result = subprocess.run([binary], text=True, capture_output=True, timeout=15)
if args.expected_failure:
    assert result.returncode and cases[0]["name"] in result.stderr, result.stderr
else:
    assert result.returncode == 0, result.stderr
print(f"SQLite agreed on {len(cases)} vectors. Rust {'reproduced the exact-capacity rejection' if args.expected_failure else 'agreed on all vectors'}.")
