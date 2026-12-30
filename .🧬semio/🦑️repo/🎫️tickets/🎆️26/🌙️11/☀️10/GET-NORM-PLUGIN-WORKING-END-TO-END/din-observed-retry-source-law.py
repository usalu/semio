import json
import sqlite3
from pathlib import Path

decode = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode")
native = (decode / "🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs").read_text()
fixture = json.loads((decode / "🏭️construction/📦️effect/🧪️tests/recovery-slot.json").read_text())
editor = (Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎯️evaluation-work/🦀️.rs")).read_text()
cases = [("untouchedRetryable",1,0,0,0),("refusedRetryable",1,0,0,1),("completedRetryable",1,1,1,0),("pausedRetryable",1,1,0,0),("resumedRetryable",0,1,1,0)]
db = sqlite3.connect(":memory:")
db.execute("create table cases (name text, untouched integer, entered integer, work integer, failed integer)")
db.executemany("insert into cases values (?,?,?,?,?)", cases)
expected = {name: bool(value) for name, value in db.execute("select name, untouched and not entered and work=0 and not failed from cases")}
assert expected == {name: fixture[name] for name, *_ in cases}
assert "pub fn retryable_without_semantic_custody(&self)->bool{self.retryable_without_semantic_custody}" in native
assert "let retryable_without_semantic_custody=unstarted&&!entered&&work==0&&failure.is_none();" in native
assert "self.drive_live_handoff(generation, canonical_revision, cx)?" in editor
assert "self.drive_local_arm(generation, canonical_revision, cx)?" in editor
assert editor.count("let source = self.read.source(generation, revision)?;") >= 2
print("five native fixture cases match independent SQLite; arm and handoff borrow their own source")
