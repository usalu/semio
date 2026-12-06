from pathlib import Path
import importlib.util
import json
import sqlite3
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("watch", HERE / "reverse-watch-only.py")
watch = importlib.util.module_from_spec(spec)
spec.loader.exec_module(watch)

class Cases(unittest.TestCase):
    def test_incarnation_transitions_against_sqlite(self):
        db = sqlite3.connect(":memory:")
        for c in json.loads((HERE / "reverse-watch-only-cases.json").read_text()):
            value = watch.incarnation("owned", c["current"], c["absent"], c["terminal"])
            oracle = db.execute("select case when ? then 'terminal' when ? = 'owned' then 'live' when ? is null and ? then 'terminal' else 'abort' end", (c["terminal"], c["current"], c["current"], c["absent"])).fetchone()[0]
            self.assertEqual(value, oracle, c["name"])
            self.assertEqual(value, c["expected"], c["name"])
        state = watch.incarnation("owned", None, True, False)
        self.assertEqual(watch.incarnation("owned", "replacement", False, state == "terminal"), "terminal")
        db.close()

    def test_receipt_requires_unique_exact_record(self):
        markers = {"dev": 1, "http": 2, "browser": 3}
        self.assertTrue(watch.launch_evidence(['Barrier ready 2333', json.dumps(markers)], markers))
        self.assertFalse(watch.launch_evidence([json.dumps(markers), json.dumps(markers)], markers))
        self.assertFalse(watch.launch_evidence([json.dumps(markers)], dict(markers, browser=4)))
        self.assertFalse(watch.launch_evidence([json.dumps(markers)], {"dev": 1}))

if __name__ == "__main__":
    unittest.main()
