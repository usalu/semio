"""🔎️ SQLite state-machine oracle for the prospective original-source archive page law."""
import json
import pathlib
import sqlite3

data = json.loads(pathlib.Path(__file__).with_name("🧫️outbound-archive-pages.json").read_text())
def u64(value):
    return value.isascii() and value.isdecimal() and (value == "0" or not value.startswith("0")) and int(value) <= 2**64 - 1
assert u64("18446744073709551615") and not u64("18446744073709551616") and not u64("01")
numeric = ("instance", "activation", "lifetime", "operation", "generation", "children", "incarnation")
db = sqlite3.connect(":memory:")
db.executescript("""
CREATE TABLE pages (n INTEGER PRIMARY KEY, hex TEXT NOT NULL, bytes INTEGER NOT NULL);
CREATE TABLE owner (instance TEXT, activation TEXT, lifetime TEXT, operation TEXT, source TEXT, revision TEXT, generation TEXT, children TEXT, incarnation TEXT);
CREATE TABLE state (phase TEXT, frontier INTEGER, page INTEGER, offered TEXT, owned INTEGER, last_offset INTEGER, last_length INTEGER);
""")
db.executemany("INSERT INTO pages VALUES (?,?,?)", [(n, hexstr, len(hexstr)//2) for n, hexstr in enumerate(data["pages"])])
db.execute("INSERT INTO owner VALUES (?,?,?,?,?,?,?,?,?)", tuple(data["owner"][k] for k in ("instance", "activation", "lifetime", "operation", "source", "revision", "generation", "children", "incarnation")))
decision = """
SELECT CASE
 WHEN :instance <> owner.instance OR :activation <> owner.activation OR :lifetime <> owner.lifetime OR :operation <> owner.operation OR :source <> owner.source THEN 'foreign'
 WHEN :action NOT IN ('abort','retire') AND phase = 'stale' THEN 'stale'
 WHEN phase = 'live' AND :action NOT IN ('abort','retire') AND (:revision <> owner.revision OR :generation <> owner.generation OR :children <> owner.children OR :incarnation <> owner.incarnation) AND NOT :grant THEN 'pending'
 WHEN phase = 'live' AND :action NOT IN ('abort','retire') AND (:revision <> owner.revision OR :generation <> owner.generation OR :children <> owner.children OR :incarnation <> owner.incarnation) THEN 'stale'
 WHEN :action = 'retire' AND phase NOT IN ('finished','aborting') THEN 'unavailable'
 WHEN :action <> 'retire' AND phase <> 'live' AND NOT (:action = 'abort' AND phase = 'stale') THEN 'unavailable'
 WHEN :action = 'offer' AND (p.hex IS NULL OR :offset <> frontier) THEN 'wrong-range'
 WHEN :action = 'ack' AND NOT (coalesce(offered IS NOT NULL AND :offset = frontier AND :length = length(offered)/2,0) OR coalesce(:offset = last_offset AND :length = last_length,0)) THEN 'wrong-range'
 WHEN :action = 'finish' AND (frontier <> (SELECT sum(bytes) FROM pages) OR offered IS NOT NULL) THEN 'wrong-range'
 WHEN NOT :grant THEN 'pending'
 WHEN :action = 'retire' AND :retirement <> 'closed' THEN 'pending'
 WHEN :action = 'offer' AND offered IS NULL THEN 'offered'
 WHEN :action = 'offer' THEN 'replay'
 WHEN :action = 'ack' AND :offset = last_offset AND :length = last_length THEN 'ack-replay'
 WHEN :action = 'ack' THEN 'acknowledged'
 WHEN :action = 'finish' THEN 'complete'
 WHEN :action = 'abort' THEN 'aborting'
 ELSE 'retired' END, p.hex
FROM state CROSS JOIN owner LEFT JOIN pages p ON p.n = state.page
"""
for scenario in data["cases"]:
    db.execute("DELETE FROM state")
    db.execute("INSERT INTO state VALUES ('live',0,0,NULL,0,NULL,NULL)")
    for step in scenario["steps"]:
        who = data["owner"] | step.get("who", {})
        assert all(u64(who[key]) for key in numeric)
        args = who | {"action": step["action"], "offset": step.get("offset"), "length": step.get("length"), "grant": step.get("grant", True), "retirement": step.get("retirement", "pending")}
        result, page = db.execute(decision, args).fetchone()
        if result == "stale": db.execute("UPDATE state SET phase='stale'")
        if result == "offered": db.execute("UPDATE state SET offered = ?", (page,))
        if result == "acknowledged": db.execute("UPDATE state SET last_offset=frontier, last_length=length(offered)/2, frontier = frontier + length(offered)/2, page = page+1, offered = NULL")
        if result == "complete": db.execute("UPDATE state SET phase='finished', owned=1")
        if result in ("aborting", "retired"): db.execute("UPDATE state SET phase=?", (result,))
        phase, frontier, owned = db.execute("SELECT phase,frontier,owned FROM state").fetchone()
        actual = {"result": result, "state": phase, "frontier": frontier, "owned": bool(owned), "durable": "unknown"}
        if result in ("offered", "replay"): actual["bytes"] = page
        assert actual == step["expect"], (scenario["name"], step["action"], actual, step["expect"])
b = data["boundary"]
count, last, total = db.execute("""WITH RECURSIVE seq(n,bytes) AS (SELECT 0, min(:page,:total) UNION ALL SELECT n+1, min(:page,:total-(n+1)*:page) FROM seq WHERE (n+1)*:page < :total) SELECT count(*), min(CASE WHEN (n+1)*:page >= :total THEN bytes END), sum(bytes) FROM seq""", {"page": b["pageBytes"], "total": b["totalBytes"]}).fetchone()
assert (count, last, total) == (b["expectedPages"], b["lastBytes"], b["totalBytes"])
print(f"SQLite {sqlite3.sqlite_version}: {len(data['cases'])} traces and large boundary passed")
