"""🧪 Attribute warden suspensions to a case's own pids and archive an attempt (no browser)."""
import json
from pathlib import Path
import tempfile

import case_retry

with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    journal = root / "alarms.jsonl"
    rows = [{"atMs": 10, "action": "suspend", "pid": 7, "kind": "vite", "level": "guard", "reason": "guard"},
            {"atMs": 20, "action": "resume", "pid": 7}, {"atMs": 30, "action": "suspend", "pid": 8},
            {"atMs": 99, "action": "suspend", "pid": 7}]
    journal.write_text("".join(json.dumps(row) + "\n" for row in rows) + "not json\n")
    found = case_retry.suspension_evidence({7}, 0, 50, journal)
    assert [event["atMs"] for event in found] == [10], found
    assert case_retry.suspension_evidence({9}, 0, 50, journal) == []
    assert case_retry.tree({1}, {2: 1, 3: 2, 4: 9}) == {1, 2, 3}
    (root / "t.claim").write_text("1"); (root / "t-report.json").write_text("{}"); (root / "t.status").write_text("1"); (root / "u-report.json").write_text("{}")
    folder = case_retry.archive_attempt(root, "t", 1)
    assert sorted(path.name for path in folder.iterdir()) == ["t-report.json", "t.status"]
    assert (root / "t.claim").exists() and (root / "u-report.json").exists()
print("case retry attribution valid")
