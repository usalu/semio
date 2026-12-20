"""📈️ Verify the dashboard Fleet overview history fixture with SQLite."""

import csv
import sqlite3
from pathlib import Path


FIXTURES = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/📊️fleet")
PRESETS = {"full": ("cpu", "units"), "host": ("cpu",), "build": ("units",), "compact": ()}


def load(name):
    with (FIXTURES / name).open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


def expected(cell):
    return [tuple(map(float, point.split(":"))) for point in cell.split("|") if point]


def check(database, row):
    preset = row["preset"]
    visited = 0
    for metric in ("cpu", "units"):
        actual = []
        if metric in PRESETS[preset]:
            aggregate = "avg" if metric == "cpu" else "sum"
            actual = database.execute(
                f"""
                SELECT start, width, {aggregate}(low), {aggregate}(high),
                       {aggregate}(mean), {aggregate}(last)
                FROM points WHERE freshness = 'live' AND metric = ?
                GROUP BY start, width ORDER BY start
                """,
                (metric,),
            ).fetchall()
            visited += database.execute(
                "SELECT count(*) FROM points WHERE freshness = 'live' AND metric = ?",
                (metric,),
            ).fetchone()[0]
        assert actual == expected(row[metric]), (preset, metric, actual, row[metric])
    return visited


if __name__ == "__main__":
    source = load("overview-history-input.csv")
    outputs = load("overview-history-output.csv")
    with sqlite3.connect(":memory:") as database:
        database.execute(
            """CREATE TABLE points(origin TEXT, freshness TEXT, metric TEXT,
                                   start INTEGER, width INTEGER, low REAL, high REAL, mean REAL, last REAL)"""
        )
        database.executemany("INSERT INTO points VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)", (tuple(row.values()) for row in source))
        visited = {row["preset"]: check(database, row) for row in outputs}
        assert visited.keys() == PRESETS.keys(), visited
    print(f"SQLite verified {len(outputs)} presets and points visited {visited}")
