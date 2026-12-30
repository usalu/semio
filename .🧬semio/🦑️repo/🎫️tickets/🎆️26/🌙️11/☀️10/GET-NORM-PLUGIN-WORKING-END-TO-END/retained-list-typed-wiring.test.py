from pathlib import Path
import sqlite3
r=Path("🧰️framework/🔨️modules/📡️replication")
owner=(r/"🎮️mutation/🧳️retained/🦀️.rs").read_text()
facade=(r/"📦️packages/🦀️rust/🦀️.rs").read_text()
db=sqlite3.connect(":memory:")
for item in ("pub mod list_plan","pub mod list_editor","pub mod typed_root","RetainedListPlan","RetainedListDiffApply","RetainedKeyByteCursor"):
    assert db.execute("select instr(?,?)",(owner,item)).fetchone()[0], item
for item in ("RetainedDiagnosticList","RetainedDiagnosticPart","TextReadView"):
    assert db.execute("select instr(?,?)",(owner,item)).fetchone()[0], item
for item in ("retained_list_diff_fragment","typed_root_retained"):
    assert db.execute("select instr(?,?)",(facade,item)).fetchone()[0], item
for path in ("🗺️list-plan/🦀️.rs","🪜️list-editor/🦀️.rs","🌳️typed-root/🦀️.rs"):
    assert (r/"🎮️mutation/🧳️retained"/path).is_file(),path
print("retained list and typed-root owners are mounted and exported")
