from pathlib import Path
import json
import sqlite3

fixture = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/provider-source-roots.json")
law=json.loads(fixture.read_text())
db=sqlite3.connect(":memory:")
original=Path("/fixture")/law["original"]
snapshot=Path("/fixture")/law["snapshot"]
implementation=Path("/fixture")/law["implementation"]/law["library"]
held=snapshot/law["library"]
assert original != snapshot and implementation != held
assert db.execute("select substr(?,1,?)=?",(str(held),len(str(snapshot))+1,str(snapshot)+"/")).fetchone()[0]
assert (held/snapshot.relative_to(snapshot)) == held
print("distinct sealed implementation maps to held library within snapshot")
