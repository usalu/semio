"""🧪️ Compare dashboard language, session and replay witnesses with SQLite."""
from hashlib import file_digest
import json
from pathlib import Path
import sqlite3
import sys

ticket = Path(__file__).parent
case = json.loads((ticket / "dashboard-local-replay-cases.json").read_bytes())
root = Path(sys.argv[1]).resolve(strict=True)
raw = (root / "replay.json").read_bytes()
result = json.loads(raw)
receipt = json.loads((root / "receipt.json").read_bytes())
assert receipt["exit"] == 0 and result["sourceDigest"] == receipt["cut"]
if result.get("scope") == "local-tool":
    assert receipt["scope"] == "local-tool"
    case.update(case["localTool"])
    before, stopped, restarted = result["daemonPids"]
    assert isinstance(before, int) and stopped is None and isinstance(restarted, int) and before != restarted
else:
    assert len(result["graphDigest"]) == 64
hashes = {**receipt["subjects"], **receipt["fixtureInputs"]}
for name, wanted in hashes.items():
    with Path(name).open("rb") as stream:
        assert file_digest(stream, "sha256").hexdigest() == wanted
assert result["online"] == result["offline"] == result["restarted"]
db = sqlite3.connect(":memory:")
document = raw.decode()
rows = db.execute("""
select j.value ->> '$.language', j.value ->> '$.receipt.session',
       j.value ->> '$.receipt.commandId', j.value ->> '$.receipt.code', j.value ->> '$.receipt.status',
       j.value ->> '$.pids.parent', j.value ->> '$.pids.child',
       (select json_group_array(b.value ->> '$.name') from json_each(j.value, '$.trace') b)
from json_each(?, '$.journey') j
order by j.key
""", (document,)).fetchall()
assert [l for l, *_ in rows] == case["languages"]
assert len({session for _, session, *_ in rows if session}) == len(rows)
assert len({pid for row in rows for pid in row[5:7] if isinstance(pid, int) and pid > 0}) == len(rows) * 2
assert all((command, code, state) == (case["command"], case["exit"], case["state"])
           and json.loads(bodies) == case["bodyOrder"] for _, _, command, code, state, _, _, bodies in rows)
published = db.execute("select distinct value ->> '$.session' from json_each(?, '$.online.receipts')", (document,)).fetchall()
assert {x for x, in published} == {row[1] for row in rows}
assert len(result["online"]["logs"]) == len(rows)
for log in result["online"]["logs"]:
    assert all(fact in log for fact in case["logFacts"])
print(json.dumps({"cut": result["sourceDigest"], "graph": result.get("graphDigest"), "sessions": [row[1] for row in rows],
                  "languages": case["languages"], "replayedRecords": len(published), "verifiedInputs": len(hashes)}))
