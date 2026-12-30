from pathlib import Path
import re, sqlite3
root=Path("🧰️framework/🔨️modules")
contract=(root/"🌱️value/🧬️retained-clone/🧬️contract/🦀️.rs").read_text()
assert '#[path="🔗️shared-root/🦀️.rs"]' in contract
assert "pub use shared_root::{SharedRootCursor,SharedTypedRoot};" in contract
source=(root/"📡️replication/🎮️mutation/🔺️diff/🦀️.rs").read_text()
blocks=re.findall(r"pub trait ListDeltaView \{(.*?)\n\}",source,re.S)
assert len(blocks)==1
db=sqlite3.connect(":memory:")
db.execute("create table methods(name text unique)")
db.executemany("insert into methods values (?)",[(x,) for x in re.findall(r"fn\s+(\w+)\s*\(",blocks[0])])
assert db.execute("select count(*) from methods").fetchone()[0]==13
print("shared root mounted and one complete list-delta trait")

owned=(root/"🌱️value/🛬️decode/🧳️owned/📦️packages/🦀️rust/🦀️.rs").read_text()
assert db.execute("select instr(?,?)",(owned,"pub use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;")).fetchone()[0]
