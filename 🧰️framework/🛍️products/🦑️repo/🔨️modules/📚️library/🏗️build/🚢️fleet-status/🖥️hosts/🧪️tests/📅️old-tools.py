#!/usr/bin/env python3
"""🐍️ Independent oracle of the old-tools findings of the fleet hosts view. It shares no code with `../🟦️.ts`: it reads only the schemas (policy, finding, texts, record) and the cases and re-derives the findings and their lines.

usage: 📅️old-tools.py            run the oracle against the cases
"""
import datetime
import json
import unittest
from pathlib import Path

from jsonschema import Draft7Validator

here = Path(__file__).resolve().parent
read = lambda path: json.loads(path.read_text(encoding="utf-8"))
schema = read(here.parent / "🧬️schema" / "🔣️.json")
readiness = read(here.parents[2] / "🌐️remote-execution" / "🛰️sidecar" / "🚦️ready" / "🧬️schema" / "🔣️.json")["definitions"]
promoted = read(here.parents[2] / "🌐️remote-execution" / "🛰️sidecar" / "🚦️ready" / "🍽️serving" / "📅️promoted" / "🧬️schema" / "🔣️.json")["definitions"]["Promoted"]
cases = read(here / "🧫️old-tools.json")
definitions = schema["definitions"]
messages = definitions["Messages"]["const"]


def findings(records, at):
    result = []
    for origin, record in records.items():
        if not isinstance(record, dict) or not Draft7Validator(promoted).is_valid(record) or record["origin"] != origin:
            continue
        since = record["behindSinceMs"]
        if at - record["updatedMs"] >= readiness["ServingPolicy"]["const"]["freshMilliseconds"] or since is None:
            continue
        if at - since <= definitions["Policy"]["const"]["oldTools"]["behindMinutesAbove"] * 60000:
            continue
        promoted = datetime.datetime.fromtimestamp(record["promotedAtMs"] // 1000, datetime.timezone.utc)
        hub = origin.endswith(readiness["Policy"]["const"]["serverSuffix"])
        result.append({"id": "old-tools", "severity": "alert" if hub else "warn", "origin": origin, "promotedAt": promoted.strftime("%Y-%m-%dT%H:%MZ"), "ageSeconds": (at - since) // 1000})
    return sorted(result, key=lambda row: (row["severity"], row["origin"]))


def line(row, language):
    text = messages["finding." + row["id"]][language]
    for name, value in (("origin", row["origin"]), ("promotedAt", row["promotedAt"]), ("minutes", row["ageSeconds"] // 60)):
        text = text.replace("{" + name + "}", str(value))
    return messages["severity." + row["severity"]][language] + ": " + text


class OldTools(unittest.TestCase):
    def test_cases(self):
        for case in cases["cases"]:
            with self.subTest(case["name"]):
                rows = findings(case["promoted"], cases["atMs"])
                self.assertEqual(rows, case["expected"])
                for row in rows:
                    Draft7Validator(definitions["Finding"]).validate(row)
                for language in ("en", "de"):
                    self.assertEqual([line(row, language) for row in rows], case["lines"][language])


if __name__ == "__main__":
    unittest.main()
