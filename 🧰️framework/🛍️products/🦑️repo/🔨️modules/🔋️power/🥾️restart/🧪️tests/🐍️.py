import json
import re
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator


fixture_path = Path(__file__).with_name("🧫️cases.json")
fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
schema_path = fixture_path.parent.parent / "🧬️proof.schema.json"
schema = json.loads(schema_path.read_text(encoding="utf-8"))
validator = Draft202012Validator(schema)

def oracle(case):
    """🔬 Independently verifies lookup results and the commissioning record against JSON Schema."""
    if case.get("cancelled") or case.get("readError"):
        return False
    if case["platform"] == "darwin":
        candidates = [line.split() for line in case["pmset"].splitlines() if re.match(r"^\s*autorestart(?:\s|$)", line)]
        return candidates == [["autorestart", "1"]]
    if case["platform"] not in ("linux", "win32"):
        return False
    proof = dict(fixture["commissioning"], **case.get("proof", {}))
    return (validator.is_valid(proof) and proof["platform"] == case["platform"]
            and proof["hostname"] == fixture["hostname"] and proof["verifiedAtMs"] <= fixture["now"])


class RestartVerificationOracleTest(unittest.TestCase):
    def test_decisions(self):
        Draft202012Validator.check_schema(schema)
        for case in fixture["cases"]:
            with self.subTest(case["name"]):
                self.assertEqual(oracle(case), case["expected"])



if __name__ == "__main__":
    unittest.main()
