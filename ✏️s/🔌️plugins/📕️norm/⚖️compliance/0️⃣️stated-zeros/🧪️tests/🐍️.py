"""🧪️ The stated zeros over the shared cases, in the independent reference.

Run: `.venv/bin/python -I <this file>`.
"""

import importlib.util
import json
import pathlib
import unittest

import jsonschema

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("stated_zeros", HERE.parent / "🐍️.py")
zeros = importlib.util.module_from_spec(spec)
spec.loader.exec_module(zeros)
CASES = json.loads((HERE.parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf8"))
SCHEMA = json.loads((HERE.parent / "🧬️schema" / "🔣️.json").read_text(encoding="utf8"))


class StatedZeros(unittest.TestCase):
    def each(self, group):
        for case in CASES[group]:
            with self.subTest(case["id"]):
                yield case

    def test_basis(self):
        for case in self.each("basis"):
            self.assertEqual(zeros.basis(case["statements"], CASES["paths"], case["entry"], case["root"]), case["expected"])

    def test_faults(self):
        for case in self.each("faults"):
            self.assertEqual(zeros.faults(case["statements"], CASES["paths"], case["root"]), case["expected"])

    def test_followed(self):
        for case in self.each("followed"):
            self.assertEqual(zeros.followed(case["statements"], case["before"], case["after"]), [case["statements"][index] for index in case["kept"]])

    def test_restated(self):
        for case in self.each("restated"):
            self.assertEqual(zeros.restated(case["statements"], case["held"], case["before"], case["after"], case["renamed"]), case["expected"])

    def test_rows(self):
        for case in self.each("rows"):
            held = case["base"]
            for step in case["steps"]:
                held = zeros.applied(step, held)
            self.assertEqual(held, case["expected"])
            jsonschema.validate(held, SCHEMA)


if __name__ == "__main__":
    unittest.main()
