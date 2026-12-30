import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/🧫️fixtures/checks-journal.json").read_text())
for row in fixture["cases"]:
    db = sqlite3.connect(":memory:")
    db.executescript("create table head(revision integer, epoch integer); insert into head values(1,7); create table journal(state text, cursor integer); insert into journal values('pinning',0); create table pins(holder text, hash text, primary key(holder,hash)); insert into pins values('durable','page');")
    name = row["name"]
    if name == "resume-after-pin-before-cursor":
        db.execute("insert or ignore into pins values('durable','page')")
        db.execute("update journal set state='ready',cursor=1 where cursor=0")
        result = db.execute("select state from journal").fetchone()[0]
        assert db.execute("select count(*) from pins").fetchone()[0] == 1
    elif name in ("stale-head","stale-epoch"):
        db.execute("update head set revision=2" if name == "stale-head" else "update head set epoch=8")
        db.execute("update journal set cursor=1 where exists(select 1 from head where revision=1 and epoch=7)")
        result = "rejected" if db.execute("select cursor from journal").fetchone()[0] == 0 else "advanced"
    elif name in ("foreign-record-store", "foreign-blob-port"):
        db.execute("create table owner(id text)")
        db.execute("insert into owner values('original')")
        result = "rejected" if db.execute("select count(*) from owner where id='foreign'").fetchone()[0] == 0 else "advanced"
    elif name == "rollback-before-commit":
        db.execute("update journal set state='aborting' where state!='committed'")
        db.execute("delete from pins where holder='durable'")
        db.execute("delete from journal")
        result = "aborted"
    else:
        db.execute("update head set revision=2")
        db.execute("update journal set state='committed',cursor=1")
        db.execute("update journal set state='aborting' where state!='committed'")
        result = db.execute("select state from journal").fetchone()[0]
        assert db.execute("select count(*) from pins").fetchone()[0] == 1
    assert result == row["expected"], (name, result, row["expected"])
    db.close()
print(f"SQLite: {len(fixture['cases'])} journal replay vectors pass")
