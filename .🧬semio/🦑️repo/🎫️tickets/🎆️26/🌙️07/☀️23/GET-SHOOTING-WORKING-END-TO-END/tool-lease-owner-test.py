import hashlib, json, pathlib, sqlite3
f=json.loads(pathlib.Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/🔣️tool-lease-owner.json").read_text())
p=pathlib.Path(f["owner"]); source=p.read_text()
body=source[source.index("#[doc(hidden)]"):]
db=sqlite3.connect(":memory:")
db.execute("create table proof (observed text, expected text)")
db.execute("insert into proof values (?, ?)",(hashlib.sha256(body.encode()).hexdigest(),f["bodySha256"]))
assert db.execute("select observed = expected from proof").fetchone()[0]
assert 'pub use original_tool_lease::OriginalToolLeaseAdmission;' in pathlib.Path(f["root"]).read_text()
assert 'pub mod jobs_lease;' not in pathlib.Path(f["jobsRoot"]).read_text()
for consumer in f["consumers"]:
 text=pathlib.Path(consumer).read_text()
 assert 'semio_plugin_operation::OriginalToolLeaseAdmission' in text
 assert 'jobs_lease::OriginalToolLeaseAdmission' not in text
print("exact declaration and drop body preserved; canonical owner and three consumers verified")
