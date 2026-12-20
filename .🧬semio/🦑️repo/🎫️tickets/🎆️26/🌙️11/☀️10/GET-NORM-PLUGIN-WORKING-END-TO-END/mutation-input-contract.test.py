from pathlib import Path
import sqlite3
f=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🪪️mutation-leaf-attrs-and-schema-index/🧮️inputs.rs")
s=f.read_text()
db=sqlite3.connect(":memory:")
for needle in ("compiled.shows_inputs", "shows_inputs: #shows"):
 assert db.execute("select instr(?, ?)",(s,needle)).fetchone()[0]==0,needle
for needle in ("compiled.definitions_json","compiled.seed_definitions_json","framework_document_sha256"):
 assert db.execute("select instr(?, ?)",(s,needle)).fetchone()[0]>0,needle
test=Path("🧰️framework/🔨️modules/🛂️manifest/🔡️mutation-inputs/🏗️compiler/🧪️tests/🦀️.rs").read_text()
assert db.execute("select instr(?, ?)",(test,"compiled.shows_inputs")).fetchone()[0]==0
for needle in ("compiled.definitions_json","compiled.seed_definitions_json","Sha256::digest"):
 assert db.execute("select instr(?, ?)",(test,needle)).fetchone()[0]>0
print("mutation input contract: 9 checks passed")
