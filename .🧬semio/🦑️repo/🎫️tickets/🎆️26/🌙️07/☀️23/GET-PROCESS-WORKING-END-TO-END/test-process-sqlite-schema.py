import re
import sqlite3
import unittest
from pathlib import Path


def snapshot_directory():
    root = next(parent for parent in Path(__file__).resolve().parents if (parent / "📜️script.ts").is_file())
    return root / "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot"


class ProcessSqliteSchemaTest(unittest.TestCase):
    def setUp(self):
        path = snapshot_directory()
        self.db = sqlite3.connect(":memory:")
        self.addCleanup(self.db.close)
        self.db.execute("PRAGMA foreign_keys=ON")
        self.db.executescript((path / "🗄️.sql").read_text(encoding="utf-8"))
        projection = (path / "🦀️.rs").read_text(encoding="utf-8").split("fn columns", 1)[0]
        self.expected = {name: int(width) for name, width in re.findall(r'\("(process3_\w+)", (\d+)\)', projection)}

    def test_tables_and_binary64_columns_match_the_projection(self):
        actual = {}
        for (name,) in self.db.execute("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY rowid"):
            columns = self.db.execute("SELECT name, type, [notnull] FROM pragma_table_info(?) ORDER BY cid", (name,)).fetchall()
            actual[name] = len(columns)
            floats = [column for column, kind, _ in columns if kind == "REAL"]
            sidecars = [(f"{column}{suffix}", kind, 1) for column in floats for suffix, kind in (("_ieee754_bits", "INTEGER"), ("_numeric_class", "TEXT"))]
            if sidecars:
                self.assertEqual(columns[-len(sidecars):], sidecars, name)
        self.assertEqual(list(actual.items()), list(self.expected.items()))

    def test_snapshot_owns_steps_and_recipes(self):
        self.db.execute("INSERT INTO process3_document VALUES (1, 'stock', 'Stock')")
        self.db.execute("INSERT INTO process3_step VALUES (1, 1, 0, 'cut', 'Cut', 'stock', 1)")
        self.db.execute("INSERT INTO process3_measure VALUES (1, 1, 'cut')")
        self.db.execute("INSERT INTO process3_solid VALUES (1, 'box')")
        self.db.execute("INSERT INTO process3_measure_cut VALUES (1, 1, 1)")
        self.assertEqual(self.db.execute("SELECT input FROM process3_step WHERE native_id = 'cut'").fetchone(), ("stock",))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO process3_recipe_disc_cut VALUES (1, 1, 'diameter', 'kerf', 'axial', NULL)")
        self.assertEqual(self.db.execute("PRAGMA foreign_key_check").fetchall(), [])


if __name__ == "__main__":
    unittest.main()
