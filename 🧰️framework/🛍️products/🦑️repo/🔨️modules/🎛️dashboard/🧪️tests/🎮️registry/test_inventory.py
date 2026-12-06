"""🎮️ Check dashboard inventory ownership and publication against SQLite."""
import json
from pathlib import Path
import sqlite3
import unittest

FIXTURES = Path(__file__).resolve().parents[1] / "🧫️fixtures" / "🎮️registry"


def fixture(name):
    return json.loads((FIXTURES / name).read_bytes())


class InventoryContract(unittest.TestCase):
    def test_project_aliases(self):
        contract = fixture("project-aliases.json")
        for case in contract["cases"]:
            with self.subTest(case=case), sqlite3.connect(":memory:") as db:
                db.execute("CREATE TABLE projects(name TEXT PRIMARY KEY, root TEXT NOT NULL)")
                db.executemany("INSERT OR REPLACE INTO projects VALUES (?,?)", contract["graph"])
                conflicts = 0
                for declared, root in case["manifests"]:
                    first = db.execute("SELECT MIN(name) FROM projects WHERE root=?", (root,)).fetchone()[0]
                    name = declared or first or ("workspace" if root == "." else root.rsplit("/", 1)[-1])
                    if db.execute("SELECT 1 FROM projects WHERE name=? AND root<>?", (name, root)).fetchone():
                        conflicts += 1
                        continue
                    db.execute("DELETE FROM projects WHERE root=?", (root,))
                    db.execute("INSERT INTO projects VALUES (?,?)", (name, root))
                actual = db.execute("SELECT name,root FROM projects ORDER BY name").fetchall()
                self.assertEqual(list(map(list, actual)), case["expected"])
                self.assertEqual(conflicts, case["conflicts"])

    def test_catalogue_publication(self):
        files = fixture("🏗️workspace.json")["files"]
        manifests = [(row["path"], json.dumps(row["json"], sort_keys=True))
                     for row in files if row["path"].endswith("📋️project.json") and "json" in row]
        graph = next(row["json"] for row in files if row["path"].endswith("/canonical.json"))
        for case in fixture("catalogue-publication.json")["cases"]:
            with self.subTest(case=case["name"]), sqlite3.connect(":memory:") as db:
                db.executescript("""
                    CREATE TABLE physical(path TEXT PRIMARY KEY, body TEXT);
                    CREATE TABLE cached(path TEXT PRIMARY KEY, body TEXT);
                    CREATE TABLE candidates(path TEXT PRIMARY KEY);
                    CREATE VIEW sources AS SELECT * FROM physical WHERE path IN candidates;
                """)
                db.executemany("INSERT INTO physical VALUES (?,?)", manifests)
                if case["warm"]:
                    db.execute("INSERT INTO cached SELECT * FROM physical")
                roots = [project["root"] for project in graph["projects"].values()]
                candidates = [("📋️project.json" if root == "." else root+"/📋️project.json",) for root in roots]
                db.executemany("INSERT OR IGNORE INTO candidates VALUES (?)", [("📋️project.json",), *candidates])
                db.execute("INSERT OR IGNORE INTO candidates SELECT path FROM cached")
                addition = case["addition"]
                if addition:
                    db.execute("INSERT OR REPLACE INTO physical VALUES (?,?)",
                               (addition["path"], json.dumps(addition["manifest"], sort_keys=True)))
                changed = not case["warm"] or bool(db.execute("""
                    SELECT EXISTS(SELECT * FROM sources EXCEPT SELECT * FROM cached)
                        OR EXISTS(SELECT * FROM cached EXCEPT SELECT * FROM sources)
                """).fetchone()[0])
                discovered = db.execute("SELECT EXISTS(SELECT path FROM physical EXCEPT SELECT path FROM sources)").fetchone()[0]
                generation = int(changed) + discovered
                self.assertEqual(["known"] + (["sources"] if changed else []) + ["complete"], case["phases"])
                self.assertEqual([0] + ([1] if changed else []) + [generation], case["generation"])
                self.assertEqual(1 + generation, case["projections"])
                self.assertEqual(generation == 0, case["shared"])


if __name__ == "__main__":
    unittest.main()
