import json
import sqlite3
from pathlib import Path


fixture = json.loads(Path(__file__).with_name("thumbnail-spatial.cases.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE pixels(x INT, y INT, r INT, g INT, b INT, a INT)")
left, top, right, bottom = fixture["bounds"]
width, height = fixture["width"], fixture["height"]
for case in fixture["cases"]:
    edits = {(x, y): color for x, y, color in case["edits"]}
    samples = []
    for y in range(1, height - 1):
        for x in range(1, width - 1):
            color = "white"
            if left <= x < right and top <= y < bottom:
                color = case["edge"] if x in (left, right - 1) or y in (top, bottom - 1) else case["fill"]
            samples.append((x, y, *fixture["palette"][edits.get((x, y), color)]))
    db.execute("DELETE FROM pixels")
    db.executemany("INSERT INTO pixels VALUES (?, ?, ?, ?, ?, ?)", samples)
    observed = db.execute("""
        WITH hue AS (
          SELECT *, CASE
            WHEN a < 250 THEN 'neutral'
            WHEN min(r,g,b) >= 200 THEN 'white'
            WHEN r > 180 AND max(g,b) < 80 THEN 'red'
            WHEN b > 180 AND max(r,g) < 80 THEN 'blue'
            ELSE 'neutral' END AS color
          FROM pixels
        ), shape AS (
          SELECT min(x) AS l, max(x) AS r, min(y) AS t, max(y) AS b,
            count(*) AS marked, count(*) FILTER(WHERE color='red') AS red,
            count(*) FILTER(WHERE color='blue') AS blue
          FROM hue WHERE color <> 'white'
        ), checks AS (
          SELECT count(*) FILTER(WHERE color='neutral' AND
            (x IN (shape.l,shape.r) OR y IN (shape.t,shape.b))) AS edge,
            count(*) FILTER(WHERE
              x > shape.l AND x < shape.r AND y > shape.t AND y < shape.b
              AND color <> CASE WHEN red >= blue THEN 'red' ELSE 'blue' END) AS interior
          FROM hue CROSS JOIN shape
        )
        SELECT CASE WHEN marked=0 THEN NULL
          WHEN (red>0)=(blue>0) OR interior>0 THEN 'other'
          WHEN red>0 THEN 'red' ELSE 'blue' END, marked, edge, interior
        FROM shape CROSS JOIN checks
    """).fetchone()
    expected = tuple(case[key] for key in ("color", "marked", "edgeNeutral", "interiorMismatch"))
    assert observed == expected, (case["id"], observed, expected)
    print(case["id"], observed)
