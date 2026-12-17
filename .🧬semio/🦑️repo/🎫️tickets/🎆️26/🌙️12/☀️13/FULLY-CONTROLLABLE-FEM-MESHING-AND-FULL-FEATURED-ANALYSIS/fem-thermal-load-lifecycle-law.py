import json
from pathlib import Path
import sqlite3
import sys

ticket = Path(__file__).parent
fixture = json.loads((ticket / "fem-thermal-load-lifecycle.json").read_text(encoding="utf-8"))
reports = [json.loads(Path(path).read_text(encoding="utf-8")) for path in sys.argv[1:]]
assert len(reports) == 2 and {report["dimension"] for report in reports} == {"2d", "3d"}
assert all(report["pass"] for report in reports)
assert len({report["wasmSha256"] for report in reports}) == 1
routes = {report["route"] for report in reports}
assert len(routes) == 1

with sqlite3.connect(":memory:") as database:
    database.executescript("""
        CREATE TABLE loads (
            dimension TEXT,
            argument TEXT,
            target TEXT,
            id TEXT CHECK (id <> ''),
            PRIMARY KEY (dimension, argument),
            UNIQUE (dimension, id)
        );
        CREATE TABLE temperatures (dimension TEXT, argument TEXT, step INTEGER, value REAL);
        CREATE TABLE owners (dimension TEXT, argument TEXT, step INTEGER, name TEXT);
    """)
    for report in reports:
        dimension = report["dimension"]
        for load in report["observations"]:
            key = (dimension, load["argument"])
            database.execute("INSERT INTO loads VALUES (?, ?, ?, ?)", (*key, load["target"], load["id"]))
            database.executemany("INSERT INTO temperatures VALUES (?, ?, ?, ?)", ((*key, step, value) for step, value in enumerate(load["values"])))
            database.executemany("INSERT INTO owners VALUES (?, ?, ?, ?)", ((*key, step, name) for step, name in enumerate(load["cases"])))
    for dimension in ("2d", "3d"):
        expected = fixture[dimension]
        rows = database.execute("SELECT argument, target FROM loads WHERE dimension = ?", (dimension,)).fetchall()
        assert dict(rows) == expected
        for argument in expected:
            key = (dimension, argument)
            values = database.execute("SELECT value FROM temperatures WHERE dimension = ? AND argument = ? ORDER BY step", key).fetchall()
            assert values == [(fixture["initial"],), (fixture["edited"],), (fixture["edited"],)]
            cases = database.execute("SELECT name FROM owners WHERE dimension = ? AND argument = ? ORDER BY step", key).fetchall()
            assert cases == [(fixture["caseName"],), (fixture["newCase"],), (fixture["caseName"],), (fixture["newCase"],), (fixture["newCase"],)]
print("PASS SQLite correlated four thermal-load authoring histories for " + routes.pop() + " against the portable fixture")
