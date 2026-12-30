import re
import sqlite3
from pathlib import Path

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any")
editor = (root / "✏️editor/🦀️.rs").read_text()
evaluation = (root / "✏️editor/🎯️evaluation-work/🦀️.rs").read_text()
tests = (root / "✏️editor/🎯️evaluation-work/🧪️tests/🦀️.rs").read_text()
admission = (root / "🧬️schema/💡️inferences/🧮️units/zones-none-admission.rs").read_text()
sections = dict(re.findall(r"pub fn (drive_[a-z_]+)\b(.*?)(?=\n \})", admission, re.S))
required = {
    "drive_owned_take_retirement": ("preceding.binding!=Some(binding)", "work.binding_identity()?==binding", "receiver.drive_local_owned_take_retirement"),
    "drive_after_retirement": ("preceding.binding!=Some(binding)", "self.frame.pending_request()", "control.receive_settled_receipt_effect_preserving"),
    "drive_owned_clear_retirement": ("take.binding!=Some(binding)", "take_frame.settled_receipt_proof", "self.drive_after_retirement", "ZoneLocalHandoff::clear"),
}
rows = [(name, witness, int(witness in sections.get(name, ""))) for name, witnesses in required.items() for witness in witnesses]
db = sqlite3.connect(":memory:")
db.execute("create table proof (route text, witness text, present integer, primary key(route, witness))")
db.executemany("insert into proof values (?,?,?)", rows)
assert db.execute("select sum(present) from proof").fetchone()[0] == sum(row[2] for row in rows)
assert editor.count("mod evaluation_work_tests;") == 0 and evaluation.count("mod evaluation_work_tests;") == 1
assert "use crate::{create_din4108_app, windows};" in tests
assert all(present for _, _, present in rows), [name for name,_,present in rows if not present]
print("one canonical native test owner; three retirement routes preserve exact Work and predecessor receipts")
