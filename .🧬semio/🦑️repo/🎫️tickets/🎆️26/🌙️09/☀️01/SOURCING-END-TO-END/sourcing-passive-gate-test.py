"""🧪 Verify the passive gate against neutral cases and an independent SQLite oracle."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("gate", HERE / "sourcing-passive-gate.py")
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
LAUNCH = {"supervisor": 87229, "root": 87231, "plugin": "sourcing"}

def run(exit_text="0", launch=LAUNCH, digest=gate.DIGEST, observation=None):
    return gate.classify(launch, exit_text, digest, digest, observation)

class GateTest(unittest.TestCase):
    def test_cases_against_sqlite(self):
        for case in json.loads((HERE / "sourcing-passive-gate-cases.json").read_text()):
            rows = [{"id": id, "kind": kind} for id, kind in zip(gate.IDS, case["kinds"])]
            result = run(observation={"verdicts": rows, "ingressManifestMatch": case["ingress"]})
            self.assertEqual(result["status"], case["status"], case["name"])
            if result["status"] == "advisory":
                db = sqlite3.connect(":memory:")
                db.execute("create table verdicts (position integer, id text, kind text)")
                db.executemany("insert into verdicts values (?, ?, ?)", [(i, r["id"], r["kind"]) for i, r in enumerate(rows)])
                oracle = [row[0] for row in db.execute("select id from verdicts where position > 0 and kind in ('unstaged', 'stale') order by position")]
                self.assertEqual(result["build"], oracle)
                self.assertEqual(result["build"], case["build"])
    def test_refusals(self):
        self.assertEqual(run(exit_text=None)["status"], "waiting")
        self.assertEqual(run(exit_text="1")["status"], "refused")
        self.assertEqual(run(launch={**LAUNCH, "root": 1})["status"], "refused")
        self.assertEqual(run(digest="0" * 64)["status"], "refused")
        self.assertEqual(run()["status"], "blocked")
        self.assertEqual(run(observation={"verdicts": [], "ingressManifestMatch": True})["status"], "refused")

if __name__ == "__main__":
    unittest.main()
