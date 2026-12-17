import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🗣️chrome-i18n-and-switch-order/role-document-transfer.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table documents (id text primary key, pixels blob not null)")
for row in (fixture["document"], fixture["other"]):
    db.execute("insert into documents values (?,?)", (row["id"], bytes(row["pixels"])))
before = db.execute("select pixels from documents where id=?", (fixture["document"]["id"],)).fetchone()[0]
db.execute("begin") if not db.in_transaction else None
db.execute("savepoint successor")
db.execute("create temp table successor (pixels blob)")
db.execute("insert into successor select pixels from documents where id=?", (fixture["document"]["id"],))
current = db.execute("select pixels from successor").fetchone()[0] == before
other = db.execute("select pixels from documents where id=?", (fixture["other"]["id"],)).fetchone()[0] == bytes(fixture["other"]["pixels"])
db.execute("rollback to successor")
alive = db.execute("select pixels from documents where id=?", (fixture["document"]["id"],)).fetchone()[0] == before
assert {"currentPreserved": current, "otherUnchanged": other, "predecessorAliveOnFailure": alive} == fixture["expected"]
print("SQLite document ownership and rollback agree with the neutral fixture")
