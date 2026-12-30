"""🧪️ The verdict order over the committed vectors; `numpy.lexsort` is the independent third-party ranking.

Run: `.venv/bin/python -I <this file>`.
"""

import importlib.util
import json
import pathlib
import unittest

import jsonschema
import numpy

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("verdict_order", HERE.parent / "🐍️.py")
verdicts = importlib.util.module_from_spec(spec)
spec.loader.exec_module(verdicts)
CASES = json.loads((HERE.parent / "🧫️fixtures" / "⚖️governing" / "🔣️.json").read_text(encoding="utf8"))["cases"]


class Governing(unittest.TestCase):
    def test_every_status_of_the_vectors_is_in_the_schema(self):
        schema = json.loads(verdicts.SCHEMA.read_text(encoding="utf8"))
        for case in CASES:
            for check in case["checks"]:
                jsonschema.validate(check["status"], schema)

    def test_the_governing_check_agrees_with_numpy_lexsort(self):
        for case in CASES:
            checks = case["checks"]
            best = verdicts.governing(checks, lambda check: (check["status"], check["utilisation"]))
            self.assertEqual(best["id"] if best else None, case["governing"], case["id"])
            if checks:
                keys = (numpy.arange(len(checks)), [-check["utilisation"] for check in checks], [-verdicts.severity(check["status"]) for check in checks])
                self.assertEqual(checks[int(numpy.lexsort(keys)[0])]["id"], case["governing"], case["id"])

    def test_a_group_passes_only_without_a_worse_member(self):
        self.assertEqual(sorted(verdicts.verdict_order(), key=verdicts.severity, reverse=True), verdicts.verdict_order())
        with self.assertRaises(ValueError):
            verdicts.severity("passed")


class Reported(unittest.TestCase):
    def test_the_reported_utilisation_agrees_with_numpy_lexsort(self):
        path = HERE.parent / "🧫️fixtures" / "📶️reported-utilisation" / "🔣️.json"
        for case in json.loads(path.read_text(encoding="utf8"))["cases"]:
            read = lambda check: (check["status"], check["utilisation"])
            self.assertEqual(verdicts.reported_utilisation(case["checks"], read), case["reported"], case["id"])
            rated = [check for check in case["checks"] if check["utilisation"] is not None]
            if rated:
                keys = (numpy.arange(len(rated)), [-check["utilisation"] for check in rated], [-verdicts.severity(check["status"]) for check in rated])
                self.assertEqual(rated[int(numpy.lexsort(keys)[0])]["utilisation"], case["reported"], case["id"])
            else:
                self.assertIsNone(case["reported"], case["id"])


if __name__ == "__main__":
    unittest.main()
