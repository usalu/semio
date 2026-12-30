from pathlib import Path
import json
import re
import sqlite3
import subprocess

ticket = Path(__file__).parent
artifacts = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts")
branch = Path("🏅️standards/🔖️1/🪆️subsets/✳️any")
planar = next(artifacts.glob("*2d")) / branch
spatial = next(artifacts.glob("*3d")) / branch
tool = planar / "✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest"
fixture = json.loads((tool / "🧪️tests/🧫️fixtures/🔣️publication-hold.json").read_text())
grammar = (spatial / "🚪️io/📝️text/🧬️mutations/📖️.grammar.semio").read_text()
mutations = (spatial / "🧬️schema/🧬️mutations/🦀️.rs").read_text()
keywords = re.findall(r'"([^"]+)"', next(line for line in grammar.splitlines() if line.startswith("keyword = ")))
kinds = re.findall(r'"([^"]+)"', mutations.split("pub const KINDS:", 1)[1].split("];", 1)[0])
assert keywords == kinds
queued, after = fixture["queued"], fixture["afterHold"]
with sqlite3.connect(":memory:") as db:
    db.executescript("""
        create table pending (lane text, revision integer);
        create table context (revision integer, owed integer, replacing integer, restate integer, restating integer);
        insert into context values (1, 1, 1, 0, 0);
    """)
    for lane in ("chunks", "operations"):
        db.executemany("insert into pending values (?, 1)", [(lane,)] * queued[lane])
    db.executemany("insert into pending values (?, ?)", [("outbox", 1), ("delivered", 1)])
    with db:
        db.execute("update context set revision = revision + 1, owed = 0, replacing = 0, restate = 1, restating = 1")
        db.execute("delete from pending where revision < (select revision from context) and lane != 'delivered'")
    assert db.execute("select lane from pending").fetchall() == [("delivered",)]
    assert db.execute("select owed, replacing, restate, restating from context").fetchone() == tuple(after[key] for key in ("owed", "replacing", "restate", "restating"))
source = (tool / "🏃️job/🦀️.rs").read_text()
outbox = (tool / "🏃️job/📤️outbox/🦀️.rs").read_text()
invalidator = source[source.index("    fn invalidate_preview"):source.index("    fn step_value")]
hold = source[source.index("    fn hold(&mut self, held"):source.index("    fn restating(&self)")]
assert "self.invalidate_preview();" in hold
outbox_methods = outbox[outbox.index("    pub fn delivered"):outbox.index("    /// ✍️ Advances")]
bool_rust = lambda value: str(value).lower()
checks = "\n".join(f"assert_eq!(job.{key}, {bool_rust(after[key])});" for key in ("owed", "replacing", "restate", "restating"))
harness = f"""
struct Outbox {{ delivered: bool, abandoned: bool }}
impl Outbox {{
{outbox_methods}
}}
struct Job {{ chunks: Vec<u8>, operations: Vec<u8>, owed: bool, replacing: bool, restate: bool, restating: bool, outbox: Option<Outbox> }}
impl Job {{
{invalidator}
}}
fn main() {{
    let mut job = Job {{ chunks: vec![1; {queued["chunks"]}], operations: vec![1; {queued["operations"]}], owed: {bool_rust(queued["owed"])}, replacing: {bool_rust(queued["replacing"])}, restate: false, restating: false, outbox: Some(Outbox {{ delivered: false, abandoned: false }}) }};
    job.invalidate_preview();
    assert_eq!(job.chunks.len(), {after["chunks"]});
    assert_eq!(job.operations.len(), {after["operations"]});
    assert_eq!(job.outbox.as_ref().unwrap().spent(), {bool_rust(after["discardUndelivered"])});
    {checks}
    job.outbox = Some(Outbox {{ delivered: true, abandoned: false }});
    job.invalidate_preview();
    assert!(job.outbox.as_ref().unwrap().delivered && !job.outbox.as_ref().unwrap().abandoned);
}}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
code = generated / "planar-publication-hold.rs"
binary = generated / "planar-publication-hold"
code.write_text(harness)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
try:
    subprocess.run([str(rust), "--edition=2021", str(code), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
finally:
    code.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
print(f"Verified the planar hold invalidator and independent SQLite transition. The spatial text grammar matches all {len(kinds)} registered keywords.")
