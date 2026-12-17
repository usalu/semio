from pathlib import Path
import re, sqlite3
r=Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805")
p=next(r.rglob("🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio")); c=next(r.rglob("🚪️io/💾️binary/🧬️mutations/🦀️.rs"))
records=re.findall(r"^record ([a-z0-9-]+) tag=(\d+)$",p.read_text(),re.M); used=re.findall(r"protocol_record::tag_u8\(WIRE_PROTOCOL, \"([^\"]+)\"\)",c.read_text())
db=sqlite3.connect(":memory:");db.execute("create table tags(name text primary key, tag integer not null unique check(tag between 0 and 255))");db.executemany("insert into tags values(?,?)",[(n,int(t)) for n,t in records])
assert {n for n,_ in records}==set(used), (set(used)-{n for n,_ in records}, {n for n,_ in records}-set(used))
assert db.execute("select tag from tags where name=?",("change-product-records",)).fetchone()==(19,)
print(len(records),"native protocol tags unique and complete; product records tag 19")
