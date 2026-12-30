import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/ARCHITECT-SPACE-PROGRAMMING-RELEASE-READINESS/folder-witness.json").read_text())
for row in cases:
    db = sqlite3.connect(":memory:")
    db.executescript("create table guard(doc text primary key, version integer); create table accepted(doc text, session text, incarnation text, generation text, version integer); create table head(doc text primary key, bytes blob);")
    db.execute("insert into guard values(?,?)",(row["writerDocument"],row["actual"]))
    db.execute("insert into accepted values(?,?,?,?,?)",(row["observedDocument"],row["observedSession"],row["observedIncarnation"],row["observedGeneration"],row["observed"]))
    if row["acceptedRead"]:
        db.execute("update accepted set version=? where doc=? and session=?",(row["candidate"],row["observedDocument"],row["observedSession"]))
    if row["actual"]:
        db.execute("insert into head values(?,?)",(row["writerDocument"],b"old"))
    db.commit()
    with db:
        if row["cancel"] != "before":
            cursor = db.execute("update guard set version=version+1 where doc=? and version=(select version from accepted where doc=? and session=? and incarnation=? and generation=?)",(row["writerDocument"],row["writerDocument"],row["writerSession"],row["writerIncarnation"],row["writerGeneration"]))
            changed = cursor.rowcount == 1
            if changed:
                db.execute("insert into head values(?,zeroblob(?)) on conflict(doc) do update set bytes=excluded.bytes",(row["writerDocument"],row["bytes"]))
        else:
            changed = False
    result = "rejected" if not changed else "committed-unacknowledged" if row["cancel"] == "after" else "committed"
    assert result == row["result"], (row["name"],result,row["result"])
    actual_version = db.execute("select version from guard where doc=?",(row["writerDocument"],)).fetchone()[0]
    assert actual_version == row["actual"] + int(changed), row["name"]
    if changed:
        assert db.execute("select length(bytes) from head where doc=?",(row["writerDocument"],)).fetchone()[0] == row["bytes"]
    db.close()
print(f"SQLite: {len(cases)} proposed witness cases pass")
