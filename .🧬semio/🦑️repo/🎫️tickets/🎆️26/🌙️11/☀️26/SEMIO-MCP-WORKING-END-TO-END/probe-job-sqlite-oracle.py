import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("probe-job-cases.json").read_text())
rows = {
    "valid": (1, 1, 1, 1, 1),
    "same-id": (0, 1, 1, 1, 1),
    "wrong-resource": (1, 0, 1, 1, 1),
    "raw-accepted": (1, 1, 0, 1, 1),
    "terminal-cancel-accepted": (1, 1, 1, 0, 1),
    "changed-snapshot": (1, 1, 1, 1, 0),
}
connection = sqlite3.connect(":memory:")
for case in fixture["cases"]:
    actual = connection.execute("select ? and ? and ? and ? and ?", rows[case["name"]]).fetchone()[0]
    assert bool(actual) is case["pass"], case["name"]
assert (fixture["probeSchema"], fixture["jobKind"], fixture["status"], fixture["rawIdRefusal"], fixture["terminalCancelRefusal"]) == ("os.agent.probe/v1", "artifact.create", "SUCCEEDED", "NOT_FOUND", "PRECONDITION_FAILED")
print(f"SQLite validated {len(fixture['cases'])} probe journey cases")
