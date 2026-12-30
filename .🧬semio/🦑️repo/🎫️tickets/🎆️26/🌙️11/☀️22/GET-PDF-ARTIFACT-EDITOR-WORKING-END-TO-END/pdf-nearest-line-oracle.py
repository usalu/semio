"""📐️ Independently rank the PDF text hit fixtures by squared distance in SQLite."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("pdf-nearest-line-cases.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE lines (ordinal, x, baseline, size, glyphs, rotated)")
    for test in cases:
        db.execute("DELETE FROM lines")
        db.executemany("INSERT INTO lines VALUES (?, ?, ?, ?, ?, ?)", [(i, *row) for i, row in enumerate(test["lines"])])
        x, y = test["point"]
        rows = db.execute("""
            WITH projected AS (
                SELECT *, CASE WHEN rotated THEN :y ELSE :x END AS along,
                    CASE WHEN rotated THEN -:x ELSE :y END AS across
                FROM lines
            ),
            separations AS (
                SELECT *, max(x-along, along-x-size*glyphs, 0) AS dx,
                    max(baseline-0.8*size-across, across-baseline-0.2*size, 0) AS dy
                FROM projected
            )
            SELECT ordinal, glyphs, dx*dx+16*dy*dy,
                (SELECT coalesce(sum(prior.glyphs),0) FROM lines AS prior WHERE prior.ordinal<separations.ordinal),
                along, x, size
            FROM separations ORDER BY ordinal
        """, {"x": x, "y": y}).fetchall()
        best = min(rows, key=lambda row: row[2]) if rows else None
        offset = 0 if best is None else best[3] + sum(best[5]+(glyph+0.5)*best[6] < best[4] for glyph in range(best[1]))
        assert (None if best is None else best[0], offset) == (test["winner"], test["offset"]), test["name"]
        candidate = sum(row[1] for row in rows) if len(rows) > 1 else 0
        baseline = 0
        if rows:
            champion = rows[0]
            for row in rows[1:]:
                baseline += champion[1] + row[1]
                if row[2] < champion[2]:
                    champion = row
        assert (candidate, baseline) == (test["candidateVisits"], test["baselineVisits"]), test["name"]
print(f"{len(cases)} independent SQLite hit and visit controls passed")
