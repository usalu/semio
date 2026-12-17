"""Validate the early grant boundary against independently evaluated SQLite vectors."""
from pathlib import Path
import json
import sqlite3
import sys

fixture, schema = [json.loads(Path(path).read_text()) for path in sys.argv[1:]]
policy = schema["definitions"]["Policy"]["const"]
with sqlite3.connect(":memory:") as db:
    for name, facts, patch, releasing, expected in fixture["cases"]:
        host = fixture["host"] | facts
        subject = fixture["subject"] | patch
        guard = min(policy["guardMaximumMegabytes"], max(policy["guardMinimumMegabytes"], host["totalMegabytes"] * policy["guardBasisPoints"] // 10000))
        threshold = max(policy["grantOverMinimumMegabytes"], subject["grantMegabytes"] * policy["grantOverBasisPoints"] // 10000)
        observed, = db.execute("SELECT (?='warn' OR ?<?) AND ? AND ? AND NOT ? AND NOT ? AND ?-?>=?", (
            host["pressure"], host["availableMegabytes"], guard, subject["speculativeRoot"], subject["speculative"],
            subject.get("interactiveService",False), releasing, subject["megabytes"], subject["grantMegabytes"], threshold
        )).fetchone()
        assert bool(observed) == expected, name
        print(name, "ok")
