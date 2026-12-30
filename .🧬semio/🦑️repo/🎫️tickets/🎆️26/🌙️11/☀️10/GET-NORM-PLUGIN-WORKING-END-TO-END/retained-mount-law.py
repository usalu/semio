import pathlib,re,sqlite3
p=pathlib.Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🦀️.rs")
s=p.read_text()
db=sqlite3.connect(":memory:")
db.execute("create table mounts(name text)")
db.executemany("insert into mounts values(?)",[(x,) for x in re.findall(r"pub\s+mod\s+(list_plan|list_editor|typed_root)\s*;",s)])
assert db.execute("select count(*) from (select name from mounts group by name having count(*) != 1)").fetchone()[0]==0
assert db.execute("select count(*) from mounts").fetchone()[0]==3
for name in ("ListNest","RetainedNestedList","RetainedKeyBytes","RetainedListDiffApply"):
 assert name in re.findall(r"pub use list_editor::\{([^}]*)\}",s)[0]
print("retained owners mounted once and complete")
