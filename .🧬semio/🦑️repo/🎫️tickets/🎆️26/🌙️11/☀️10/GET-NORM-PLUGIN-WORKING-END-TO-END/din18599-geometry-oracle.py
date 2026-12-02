import json
import shlex
import sqlite3
import sys
from math import sqrt
from pathlib import Path


def zones(root: Path, name: str):
    """📐️ Read the zone table from a DIN V 18599 example."""
    dsl = (root / name / "🗣️.dsl.semio").read_text(encoding="utf-8")
    rows = dsl.split("\nzones ", 1)[1].split("\n}\n", 1)[0].splitlines()[1:]
    for row in rows:
        key, _, _, _, area, volume, *_ = shlex.split(row)
        yield key, float(area), float(volume)


with sqlite3.connect(":memory:") as db:
    db.create_function("sqrt", 1, sqrt)
    db.execute("CREATE TABLE zones(id TEXT, area REAL, volume REAL)")
    bounds = []
    for example in ("🎬️demo", "✅️compliant-detached", "🏢️compliant-two-zone"):
        db.execute("DELETE FROM zones")
        db.executemany("INSERT INTO zones VALUES (?, ?, ?)", zones(Path(sys.argv[1]), example))
        bounds.append(db.execute("SELECT COUNT(*), SUM(sqrt(area)) + 3 * (COUNT(*) - 1), MAX(volume / area) FROM zones").fetchone())
    assert bounds[0] == bounds[1] and bounds[2][0] == 2 and bounds[2][1] > bounds[0][1], bounds
    print(json.dumps({"demo": bounds[0], "detached": bounds[1], "two_zone": bounds[2]}))
