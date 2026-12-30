#!/usr/bin/env python3
from pathlib import Path
import sqlite3

root = Path.cwd()
base = root / "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations"
folders = ["🧩️create-part", "🗑️delete-part", "📦️create-container", "🧹️delete-container"]
bound = "protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff>"
db = sqlite3.connect(":memory:")
db.execute("create table observed(name text, has_bound integer, calls integer)")
for folder in folders:
    source = (base / folder / "🦀️.rs").read_text()
    cold = source.split("impl<Op> protocol::ColdMutationKind", 1)[1]
    signature, body = cold.split("{", 1)
    db.execute("insert into observed values (?, ?, ?)", (folder, bound in signature, body.count("self.admit::<Op>")))
assert db.execute("select count(*) from observed where has_bound != 1 or calls != 2").fetchone()[0] == 0
checker = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/🦀️.rs").read_text()
assert "M: Mutation<P> + protocol::OpBinary" in checker
print("PASS: four cold owners retain both forward and inverse admissions under the canonical Mutation bound")
