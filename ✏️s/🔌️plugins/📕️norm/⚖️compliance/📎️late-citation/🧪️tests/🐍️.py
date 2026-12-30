"""🧪️ The late citation over the committed vectors; `jsonschema` is the independent third-party validator of their shape.

Run: `.venv/bin/python -I <this file>`.
"""

import importlib.util
import json
import pathlib
import unittest

import jsonschema

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("late_citation", HERE.parent / "🐍️.py")
late = importlib.util.module_from_spec(spec)
spec.loader.exec_module(late)
VECTORS = json.loads((HERE.parent / "🧫️fixtures" / "📎️cited" / "🔣️.json").read_text(encoding="utf8"))
REGISTRY = {"verified": "verified", "open": "unverified", "open2": "unverified", "own": {"en": "Nothing printed.", "de": "Nichts gedruckt."}}


class LateCitation(unittest.TestCase):
    def test_the_vectors_follow_their_schema(self):
        jsonschema.validate(VECTORS, json.loads(late.SCHEMA.read_text(encoding="utf8")))

    def test_verdict_and_reason_follow_every_citation(self):
        for case in VECTORS["cases"]:
            row = late.cite({"status": case["built"], "ndps": [], "explanation": {"en": "Check.", "de": "Nachweis."}}, case["builtOn"], REGISTRY)
            for ids in case["citing"]:
                row = late.cite(row, ids, REGISTRY)
            self.assertEqual(row["status"], case["status"], case["id"])
            for language, lead in late.LEADS.items():
                text = row["explanation"][language]
                self.assertEqual(text.count(lead), 1 if case["listed"] else 0, case["id"])
                if case["listed"]:
                    self.assertIn(f"{lead}: {', '.join(case['listed'])}.", text, case["id"])
                self.assertEqual(text.count("(own)"), len(case["named"]), case["id"])
            self.assertEqual(late.cite(row, row["ndps"], REGISTRY), row, case["id"])


if __name__ == "__main__":
    unittest.main()
