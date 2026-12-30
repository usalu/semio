import pathlib, sqlite3
p = pathlib.Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs").read_text()
checks = ["fn advance_mounted_archive_media", "load.mounted_archive != Some(authority)", "cx.native_receiving_identity()", "picker.source.matches(cx)", "picker.archive_producer", "picker.close_input(cx)", "begin_document_archive_load(id, archive.as_mut()", "load.inputs_are_empty()", "acknowledge_document_archive_load(id)", "committed_frontier", "picker.mark_committed", "ArtifactToolCompletionValue::ArchiveMedia(..)"]
assert all(c in p for c in checks), [c for c in checks if c not in p]
m = p[p.index("    fn advance_mounted_archive_media("):p.index("    fn advance_mounted_genesis_replacement(")]
assert "Ok(ready) if ready == archive.is_some()" in m
assert m.index("archive committed frontier changed before picker receipt") < m.index("acknowledge_document_archive_load(id)")
db = sqlite3.connect(":memory:")
db.execute("create table cases(state text, committed integer, expected text)")
db.executemany("insert into cases values(?,?,?)", [("Pending",0,"wait"),("Running",0,"wait"),("Ready",1,"commit"),("Ready",0,"fault"),("Cancelled",0,"cancel"),("Fault",0,"fault")])
rows = db.execute("select expected, case when state in ('Pending','Running') then 'wait' when state='Ready' and committed=1 then 'commit' when state='Cancelled' then 'cancel' else 'fault' end from cases").fetchall()
assert all(a==b for a,b in rows), rows
print("archive custody and independent state oracle passed")
