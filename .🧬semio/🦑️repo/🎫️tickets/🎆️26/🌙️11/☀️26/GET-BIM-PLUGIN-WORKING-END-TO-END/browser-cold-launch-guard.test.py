"""🧪️ Check post-admission cold browser safety gate against SQLite."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import unittest

spec = importlib.util.spec_from_file_location("cold_guard", Path(__file__).with_name("browser-cold-launch-guard.py"))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

class GuardTest(unittest.TestCase):
    def test_admission(self):
        rows = json.loads(Path(__file__).with_name("browser-cold-launch-vectors.json").read_text())["cases"]
        db = sqlite3.connect(":memory:")
        for row in rows:
            oracle = bool(db.execute("select ? >= ? + ? and ? >= 2048 and ? = 1", (row["free"],row["hard"],row["lookahead"],row["grant"],row["alive"])).fetchone()[0])
            self.assertEqual(row["expected"], oracle, row["id"])
            self.assertEqual(module.admitted(row["free"],row["hard"],row["lookahead"],row["grant"],row["alive"]), oracle, row["id"])
        db.close()

if __name__ == "__main__":
    unittest.main()
