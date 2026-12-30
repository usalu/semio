from __future__ import annotations

import hashlib
import importlib.util
import json
import sqlite3
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location("draw_promotion_check", HERE / "draw-pages-promotion-check-dec28.py")
assert spec and spec.loader
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)


def row(path: str, data: bytes) -> dict:
    return {"path": path, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


class CustodyTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=HERE / "🗑️generated")
        self.addCleanup(self.temp.cleanup)
        root = Path(self.temp.name)
        self.candidate, self.destination = root / "candidate", root / "destination"
        self.candidate.mkdir(); self.destination.mkdir(); (self.destination / ".git").mkdir()
        for name in ("CNAME", "README.md"):
            (self.destination / name).write_text(name)
        (self.destination / ".semio-export.json").write_text(json.dumps({"current": ["old.js"]}))
        self.rows = [row("index.html", b"index"), row("asset.js", b"asset")]
        for item, content in zip(self.rows, (b"index", b"asset")):
            (self.candidate / item["path"]).write_bytes(content)
            (self.destination / item["path"]).write_bytes(content)
        (self.candidate / ".semio-site.json").write_text(json.dumps({"version": 1, "files": self.rows}))

    def installed(self, rows):
        (self.destination / ".semio-site.json").write_text(json.dumps({"version": 1, "files": rows}))

    def test_neutral_custody_cases_match_sqlite(self):
        cases = json.loads((HERE / "draw-promotion-custody-dec30.json").read_text())["cases"]
        with sqlite3.connect(":memory:") as db:
            db.execute("create table candidate(path text primary key)")
            db.execute("create table installed(path text primary key)")
            db.executemany("insert into candidate values (?)", [(item["path"],) for item in self.rows])
            for case in cases:
                db.execute("delete from installed")
                db.executemany("insert into installed values (?)", [(path,) for path in case["installed"]])
                missing = [row[0] for row in db.execute("select path from candidate except select path from installed order by path")]
                self.assertEqual(missing, case["missing"], case["id"])
                rows = [item for item in self.rows if item["path"] in case["installed"]]
                if "old.js" in case["installed"]:
                    (self.destination / "old.js").write_bytes(b"old")
                    rows.append(row("old.js", b"old"))
                self.installed(rows)
                plan = checker.inspect(self.candidate, self.destination, False)
                expected = [path + "=" + next(item["sha256"] for item in self.rows if item["path"] == path) for path in missing]
                self.assertEqual(plan["adoptions"], expected, case["id"])
                if missing:
                    with self.assertRaisesRegex(ValueError, "candidate.*not owned"):
                        checker.inspect(self.candidate, self.destination, True)
                else:
                    self.assertEqual(checker.inspect(self.candidate, self.destination, True)["candidatePathsNotOwned"], missing)

    def test_plan_pins_equal_unowned_candidate_bytes(self):
        self.installed(self.rows[:1])
        plan = checker.inspect(self.candidate, self.destination, False)
        self.assertEqual(plan["adoptions"], ["asset.js=" + self.rows[1]["sha256"]])
        self.assertNotIn("CNAME", " ".join(plan["adoptions"]))
        self.assertNotIn("README.md", " ".join(plan["adoptions"]))
        self.installed(self.rows)
        self.assertEqual(checker.inspect(self.candidate, self.destination, False)["adoptions"], [])

    def test_previously_owned_changed_file_needs_no_adoption(self):
        previous = row("asset.js", b"old")
        (self.destination / "asset.js").write_bytes(b"old")
        self.installed([self.rows[0], previous])
        self.assertEqual(checker.inspect(self.candidate, self.destination, False)["adoptions"], [])

    def test_equal_immutable_unowned_asset_is_not_adoptable(self):
        content = b"asset"; asset = row("r/123456789abc/asset.js", content)
        for root in (self.candidate, self.destination):
            target = root / asset["path"]; target.parent.mkdir(parents=True, exist_ok=True); target.write_bytes(content)
        (self.candidate / ".semio-site.json").write_text(json.dumps({"version": 1, "files": self.rows + [asset]}))
        self.installed(self.rows)
        with self.assertRaisesRegex(ValueError, "immutable"):
            checker.inspect(self.candidate, self.destination, False)

    def test_candidate_bytes_without_receipt_ownership_are_refused(self):
        self.installed(self.rows[:1])
        with self.assertRaisesRegex(ValueError, "candidate.*not owned"):
            checker.inspect(self.candidate, self.destination, True)

    def test_complete_ownership_allows_retained_and_unowned_files(self):
        old = row("old.js", b"old")
        (self.destination / "old.js").write_bytes(b"old")
        self.installed(self.rows + [old])
        result = checker.inspect(self.candidate, self.destination, True)
        self.assertEqual(result["candidatePathsNotOwned"], [])
        self.assertEqual(result["retainedOwnedPaths"], ["old.js"])
        self.assertIn("CNAME", result["unownedPaths"])
        self.assertIn("README.md", result["unownedPaths"])


if __name__ == "__main__":
    unittest.main()
