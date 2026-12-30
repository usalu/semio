import json, pathlib, sqlite3
r=pathlib.Path.cwd()
a=(r/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs").read_text()
b=(r/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs").read_text()
line=next(x for x in a.splitlines() if "pub fn admit_archive_abandon" in x)
assert line.index("archive_abandon.is_some()") < line.index("let source=prepare()?") < line.index("crate::built") < line.index("make(source)")
call=next(x for x in b.splitlines() if "owner.admit_archive_abandon(" in x)
assert "Ref::filter_map" in call and "try_borrow()" in call and "Arc::clone(&cell)" in call
assert call.index("Ref::filter_map") < call.index("Arc::clone(&cell)")
c=sqlite3.connect(":memory:")
c.execute("create table cases(existing integer, authority integer, funded integer, outcome text, clones integer)")
c.executemany("insert into cases values(?,?,?,?,?)", json.loads(pathlib.Path(__file__).with_name("archive-authority-vectors.json").read_text()))
for existing,authority,funded,outcome,clones in c.execute("select * from cases"):
 actual="ready" if existing or (authority and funded) else "fault" if not authority else "pending"
 assert (actual,int(not existing and authority and funded))==(outcome,clones)
print("archive authority and settlement vectors passed")
