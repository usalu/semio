from pathlib import Path
import re
import sqlite3

source = Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪜️list-editor/🔀️diff/🦀️.rs").read_text()
resets = re.findall(r"(?:self\.scan|self)\.off\s*=\s*([^;}]+)", source)
db = sqlite3.connect(":memory:")
db.execute("create table reset (value text)")
db.executemany("insert into reset values (?)", [(value.strip(),) for value in resets])
assert db.execute("select count(*) from reset where value != ?", ("KeyComparison::default()",)).fetchone()[0] == 0
assert len(resets) == 6
assert "struct KeyComparison{offset:usize,left:RetainedKeyByteCursor,right:RetainedKeyByteCursor,byte:Option<u8>}" in source
print("six transitions reset the complete comparison owner")
