#!/usr/bin/env python3
"""🐍️ Independent oracle of the receive-only findings of the fleet hosts view. It shares no code with `../🟦️.ts`: it reads only the schema (policy, finding, texts) and the cases and re-derives the findings and their lines.

usage: 🔇️receive-only.py            run the oracle against the cases
"""
import json
import unittest
from pathlib import Path

from jsonschema import Draft7Validator

here = Path(__file__).resolve().parent
schema = json.loads((here.parent / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))
cases = json.loads((here / "🧫️receive-only.json").read_text(encoding="utf-8"))
definitions = schema["definitions"]
messages = definitions["Messages"]["const"]


def findings(attests, at):
    result = []
    for origin, attest in attests.items():
        if attest is None:
            continue
        age = max(0, (at - attest["wallMs"]) // 1000)
        if age > definitions["Policy"]["const"]["freshness"]["liveSeconds"]:
            continue
        hub = origin.endswith("-server")
        ground = attest.get("publishGround")
        if ground in definitions["Finding"]["properties"]["ground"]["enum"]:
            result.append({"id": "receive-only", "severity": "alert" if hub else "warn", "origin": origin, "ground": ground, "ageSeconds": age})
        if hub and not attest["sync"]:
            result.append({"id": "hub-sync-off", "severity": "alert", "origin": origin, "ageSeconds": age})
    return sorted(result, key=lambda row: (row["severity"], row["origin"], row["id"]))


def line(row, language):
    text = messages["finding." + row["id"]][language]
    for name, value in (("origin", row["origin"]), ("ground", row.get("ground", "")), ("age", row["ageSeconds"])):
        text = text.replace("{" + name + "}", str(value))
    return messages["severity." + row["severity"]][language] + ": " + text


class ReceiveOnly(unittest.TestCase):
    def test_cases(self):
        for case in cases["cases"]:
            with self.subTest(case["name"]):
                rows = findings(case["attests"], cases["atMs"])
                self.assertEqual(rows, case["expected"])
                for row in rows:
                    Draft7Validator(definitions["Finding"]).validate(row)
                for language in ("en", "de"):
                    self.assertEqual([line(row, language) for row in rows], case["lines"][language])


if __name__ == "__main__":
    unittest.main()
