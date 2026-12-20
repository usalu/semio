from pathlib import Path
import sqlite3
r=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group")
files=[r/"🧪️tests/🦀️.rs",r/"🪟️mounted/🧾️receipt/📦️group/👤️member/🧪️tests/🦀️.rs"]
db=sqlite3.connect(":memory:")
for p in files:
 s=p.read_text()
 assert db.execute("select instr(?, ?)",(s,"semio_framework_job::NativeRetirementDecodeControl")).fetchone()[0] > 0
 assert db.execute("select instr(?, ?)",(s,"semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl")).fetchone()[0] == 0
print("publication Job control facade: 4 checks passed")
