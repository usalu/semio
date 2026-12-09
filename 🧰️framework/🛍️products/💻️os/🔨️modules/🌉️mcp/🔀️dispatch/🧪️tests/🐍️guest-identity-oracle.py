"""🪪️ Independent SQLite oracle for 🧫️fixtures/guest-identity.json: each request resolves to its registered guest, and requests on one guest share one instance.

Mirrors `request_targets_resolving_to_one_guest_share_one_session_instance` in 🔬️quick/🦀️.rs (see `ActionAdapter::target_instance` in ../🦀️.rs).
"""
import json, pathlib, sqlite3, sys

rows = json.loads((pathlib.Path(__file__).resolve().parent / "🧫️fixtures" / "guest-identity.json").read_text())
failed = []
for row in rows:
    db = sqlite3.connect(":memory:")
    db.execute("create table guest(artifact text primary key, plugin text, app text)")
    db.execute("create table request(position integer, artifact text)")
    db.executemany("insert into guest values(?,?,?)", [(g["artifact"], g["plugin"], g["app"]) for g in row["guests"]])
    db.executemany("insert into request values(?,?)", [(i, r["artifact"]) for i, r in enumerate(row["requests"])])
    distinct = db.execute("select count(distinct g.artifact||'/'||g.plugin||'/'||g.app) from request r join guest g using(artifact)").fetchone()[0]
    answers = [db.execute("select min(position) from request r join guest g using(artifact) where artifact=?", (a["artifact"],)).fetchone()[0] for a in row["answers"]]
    if distinct != row["distinctInstances"] or answers != [a["instanceOfRequest"] for a in row["answers"]]:
        failed.append(row["id"])
print(json.dumps({"rows": len(rows), "failed": failed}))
sys.exit(1 if failed else 0)
