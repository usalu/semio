import json
import sqlite3
from pathlib import Path

root = Path(__file__).parent
fixture = json.loads((root / "wfc-scene-publication-fixture.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as sql:
    for case in fixture["samples"]:
        raw = json.loads((root / "🗑️generated" / case["path"]).read_text(encoding="utf-8"))
        assert raw["errors"] == []
        sql.execute("DROP TABLE IF EXISTS events")
        sql.execute("CREATE TABLE events(seq INT PRIMARY KEY, category TEXT, body TEXT)")
        sql.executemany("INSERT INTO events VALUES(?, ?, ?)", [(i, category, body) for i, (category, body) in enumerate(raw["messages"])])
        marks = {
            mark: (i, int(clock), int(instances))
            for i, mark, clock, instances in sql.execute("""
                SELECT seq, json_extract(body, '$.mark'), json_extract(body, '$.clock'),
                       json_extract(body, '$.instances')
                FROM events WHERE category = 'probe'
            """)
        }
        terminal = marks["terminal"]
        observed = marks[case["traceKind"]]
        assert observed[2] == fixture["slots"] and observed[0] > terminal[0]
        if "minimumUnsolvedMs" in case:
            stale = marks["stale before input"]
            assert terminal[2] == stale[2] == 0
            assert stale[1] - terminal[1] >= case["minimumUnsolvedMs"]
            assert not sql.execute("""
                SELECT 1 FROM events
                WHERE seq BETWEEN ? AND ? AND body LIKE 'WATCH-GUEST %' AND instr(body, ?) > 0
            """, (terminal[0], stale[0], fixture["surface"])).fetchone()
            expected_lower = stale[0]
        else:
            expected_lower = 0
        produced = sql.execute("""
            SELECT seq, CAST(json_extract(patch.value, '$.base') AS INT),
                        CAST(json_extract(patch.value, '$.revision') AS INT)
            FROM events, json_each(substr(body, length('WATCH-GUEST ') + 1), '$.patches') AS patch
            WHERE body LIKE 'WATCH-GUEST %' AND seq BETWEEN ? AND ?
                AND json_extract(patch.value, '$.surface') = ?
            ORDER BY seq DESC LIMIT 1
        """, (expected_lower, observed[0], fixture["surface"])).fetchone()
        assert produced and produced[2] == produced[1] + 1
        assert sql.execute("""
            SELECT 1 FROM events WHERE seq BETWEEN ? AND ? AND body LIKE 'WATCH-BEGIN %'
              AND json_extract(substr(body, length('WATCH-BEGIN ') + 1), '$.identity.surface') = ?
              AND json_extract(substr(body, length('WATCH-BEGIN ') + 1), '$.current') = ?
              AND json_extract(substr(body, length('WATCH-BEGIN ') + 1), '$.next') = ?
        """, (produced[0], observed[0], fixture["surface"], produced[1], produced[2])).fetchone()
        print(case["name"], f"{produced[1]} to {produced[2]}", f"{observed[1] - terminal[1]} ms")
