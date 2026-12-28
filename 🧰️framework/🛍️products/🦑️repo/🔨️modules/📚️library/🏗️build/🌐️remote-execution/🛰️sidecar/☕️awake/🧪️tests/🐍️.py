#!/usr/bin/env python3
"""☕️ Independent oracle of the duty to keep a machine awake. It shares no code with `../🟦️.ts`: it reads only the schema and the cases and checks the records with `jsonschema`.

usage: 🐍️.py            run the oracle against the cases
"""
import json
import unittest
from pathlib import Path

from jsonschema import Draft7Validator

here = Path(__file__).resolve().parent
schema = json.loads((here.parent / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))
cases = json.loads((here / "🧫️cases.json").read_text(encoding="utf-8"))
policy = schema["definitions"]["Policy"]["const"]


def processes(text):
    rows = []
    for line in text.splitlines():
        pid, _, command = line.strip().partition(" ")
        if pid.isdigit() and command.strip():
            rows.append({"pid": int(pid), "command": command.strip()})
    return rows


def assertions(text, pid):
    names = set()
    for line in text.splitlines():
        words = line.split()
        if len(words) > 5 and words[0] == "pid" and words[1].split("(")[0] == str(pid) and words[5] == "named:":
            names.add(words[4])
    return sorted(names)


def screen(text):
    return True if '"IOConsoleLocked" = Yes' in text else False if '"IOConsoleLocked" = No' in text else None


def plan(row):
    table = {process["pid"]: process["command"] for process in row["processes"]}
    if policy["serviceWord"] not in table.get(row["service"], ""):
        return {"service": None, "keep": None, "end": [], "start": False}
    holders = sorted(pid for pid, command in table.items() if command == cases["holder"])
    if not row["enabled"]:
        return {"service": row["service"], "keep": None, "end": holders, "start": False}
    return {"service": row["service"], "keep": holders[0] if holders else None, "end": holders[1:], "start": not holders}


def judge(holder, held, required):
    if holder is None:
        return {"state": "missing", "lacking": required}
    if held is None:
        return {"state": "unverified", "lacking": []}
    lacking = [name for name in required if name not in held]
    return {"state": "partial" if lacking else "held", "lacking": lacking}


class Awake(unittest.TestCase):
    def check(self, kind, answer):
        for row in cases[kind]:
            with self.subTest(row["name"]):
                self.assertEqual(answer(row), row["expected"])

    def test_cases(self):
        self.check("processes", lambda row: processes(row["text"]))
        self.check("assertions", lambda row: assertions(row["text"], row["pid"]))
        self.check("screen", lambda row: screen(row["text"]))
        self.check("plan", plan)
        self.check("judge", lambda row: judge(row["holder"], row["held"], cases["required"]))

    def test_schema(self):
        Draft7Validator.check_schema(schema)
        self.assertEqual(policy["platforms"]["darwin"]["required"], cases["required"])
        self.assertEqual(" ".join(policy["platforms"]["darwin"]["holder"]).replace("{service}", "50"), cases["holder"])
        self.assertEqual(sorted(policy["platforms"]), ["darwin", "linux", "win32"])
        validator = Draft7Validator({"$ref": "#/definitions/Record", "definitions": schema["definitions"]})
        for row in cases["records"]:
            with self.subTest(row["name"]):
                self.assertEqual(validator.is_valid(row["record"]), row["valid"])


if __name__ == "__main__":
    unittest.main()
