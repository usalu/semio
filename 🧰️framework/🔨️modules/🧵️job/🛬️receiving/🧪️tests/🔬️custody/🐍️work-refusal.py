import json
import sqlite3
from pathlib import Path

law=json.loads(Path(__file__).with_name("🔣️work-refusal.json").read_text())
required,refused=sqlite3.connect(":memory:").execute("select :bodyWork + :handoffWork, (:bodyWork + :handoffWork) > :fuel",law).fetchone()
assert required==law["required"] and refused==1
print("work refusal SQLite oracle passed")
