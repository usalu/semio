from pathlib import Path
import sqlite3
r=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation")
a=(r/"🦀️.rs").read_text(); b=(r/"📥️emission/🦀️.rs").read_text();db=sqlite3.connect(":memory:")
assert db.execute("select instr(?,?)",(a,"semio_framework_job::StepLedger::clear_silent_gate()")).fetchone()[0]>0
assert db.execute("select instr(?,?)",(a,"StepContext::clear_silent_gate()")).fetchone()[0]==0
assert b.count("publication_recovery_scope:None")==2
assert b.count("pending_artifact_publication:None")==2
dispatch=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs").read_text()
assert db.execute("select instr(?,?)",(dispatch,"publication_recovery_scope:None")).fetchone()[0]>0
inline=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs").read_text()
assert db.execute("select instr(?,?)",(inline,"publication_recovery_scope:None")).fetchone()[0]>0
print("retained operation initialization: 6 checks passed")
