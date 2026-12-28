#!/usr/bin/env python3
"""☕️ Independent oracle of the awake findings of the fleet hosts view. It shares no code with `../🟦️.ts`: it reads only the schemas and the cases.

usage: ☕️awake.py            run the oracle against the cases
"""
import json
import unittest
from pathlib import Path

from jsonschema import Draft7Validator

here = Path(__file__).resolve().parent
load = lambda path: json.loads(path.read_text(encoding="utf-8"))
definitions = load(here.parent / "🧬️schema" / "🔣️.json")["definitions"]
stale = load(here.parents[2] / "🌐️remote-execution" / "🛰️sidecar" / "☕️awake" / "🧬️schema" / "🔣️.json")["definitions"]["Policy"]["const"]["staleSeconds"]
cases = load(here / "🧫️awake.json")
messages = definitions["Messages"]["const"]


def findings(case, at):
    rows = []
    for origin, age in case["hosts"].items():
        if age > definitions["Policy"]["const"]["freshness"]["liveSeconds"]:
            continue
        record = case["awakes"].get(origin)
        if record is not None and at - record["atMs"] > stale * 1000:
            record = None
        about = {"severity": "alert" if origin.endswith("-server") else "warn", "origin": origin, "ageSeconds": age}
        state = record["state"] if record else "unreported"
        if state != "held":
            rows.append({"id": "not-awake", **about, "awake": state})
        if record and record["screenLocked"]:
            rows.append({"id": "screen-locked", **about})
    return sorted(rows, key=lambda row: row["severity"])


def line(row, language):
    text = messages["finding." + row["id"]][language].replace("{origin}", row["origin"])
    if "awake" in row:
        text = text.replace("{awake}", messages["awake." + row["awake"]][language])
    return messages["severity." + row["severity"]][language] + ": " + text


class Awake(unittest.TestCase):
    def test_cases(self):
        for case in cases["cases"]:
            with self.subTest(case["name"]):
                rows = findings(case, cases["atMs"])
                self.assertEqual(rows, case["expected"])
                for row in rows:
                    Draft7Validator(definitions["Finding"]).validate(row)
                for language in ("en", "de"):
                    self.assertEqual([line(row, language) for row in rows], case["lines"][language])


if __name__ == "__main__":
    unittest.main()
