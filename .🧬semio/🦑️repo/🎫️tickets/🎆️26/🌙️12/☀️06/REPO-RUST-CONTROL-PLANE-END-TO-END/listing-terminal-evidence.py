"""🔎 Check completed listing evidence without running binaries or changing records."""
import json
from pathlib import Path
import re
import sys

if len(sys.argv) != 6:
    raise SystemExit("usage: listing-terminal-evidence.py OBSERVER_LOG BASELINE_LOG CANDIDATE_LOG BASELINE_SHA256 CANDIDATE_SHA256")
observer, baseline, candidate = map(Path, sys.argv[1:4])
expected = sys.argv[4:]
assert all(re.fullmatch(r"[0-9a-f]{64}", value) for value in expected)

def terminal(log):
    record = json.loads(log.with_name("run.json").read_bytes())
    assert record.get("state") == "finished" and record.get("exitCode") == 0
    return log.read_text(encoding="utf-8", errors="replace").splitlines()

def receipt(log, digest):
    rows = [json.loads(line) for line in terminal(log) if line.startswith("{\"kind\":\"semio-private-frozen-release\"")]
    assert len(rows) == 1
    row = rows[0]
    assert row["frontend"]["digest"] == digest
    assert re.fullmatch(r"[0-9a-f]{64}", row["receipt"]["sha256"])
    assert Path(row["frontend"]["path"]).name in ("repo","repo.exe")
    return row["receipt"]["sha256"]

receipts = [receipt(baseline, expected[0]), receipt(candidate, expected[1])]
rows = []
for line in terminal(observer):
    if line.startswith("{"):
        try: rows.append(json.loads(line))
        except json.JSONDecodeError: pass
for command in ("ticket list", "interaction list"):
    matched = [row for row in rows if row.get("command") == command]
    assert len(matched) == 1 and matched[0].get("matchingPairs") == 20 and matched[0].get("stableIdentities") == [1,1]
checks = [row for row in rows if "isolatedIndexVersions" in row]
assert len(checks) == 1 and checks[0]["isolatedIndexVersions"] == [2,4] and checks[0].get("liveIndexUnchanged") is True
print(json.dumps({"verified":True,"frontendDigests":expected,"receiptDigests":receipts,"binding":"observer invocation must be independently attested"}))
