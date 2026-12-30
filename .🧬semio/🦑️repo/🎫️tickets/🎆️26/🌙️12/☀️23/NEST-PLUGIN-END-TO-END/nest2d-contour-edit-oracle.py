from pathlib import Path
import json, sqlite3

fixture = json.loads((Path(__file__).parent / "nest2d-contour-edit-cases.json").read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table cases(name text, before_json text, after_json text, dx real, dy real)")
    for case in fixture["cases"]:
        if "after" in case:
            db.execute("insert into cases values(?,?,?,?,?)", (case["name"], json.dumps(case["before"]), json.dumps(case["after"]), *case["delta"]))
    def scalar(sql, name):
        return db.execute(sql + " from cases where name=?", (name,)).fetchone()[0]
    path = lambda col, field, axis: f"json_extract({col}, '$.{field}[{axis}]')"
    for axis, delta in [(0,"dx"),(1,"dy")]:
        before = path("before_json", "segments[1].Arc.to", axis)
        after = path("after_json", "segments[1].Arc.to", axis)
        assert scalar(f"select {after} = {before} + {delta}", "arc-cubic-join")
        before = path("before_json", "segments[2].Cubic.control1", axis)
        after = path("after_json", "segments[2].Cubic.control1", axis)
        assert scalar(f"select {after} = {before} + {delta}", "arc-cubic-join")
        for field in ["start", "segments[3].Cubic.to", "segments[3].Cubic.control2"]:
            assert scalar(f"select {path('after_json',field,axis)} = {path('before_json',field,axis)} + {delta}", "explicit-cubic-closure")
        assert scalar(f"select {path('after_json','start',axis)} = {path('before_json','start',axis)} + {delta}", "implicit-line-closure")
        assert scalar(f"select {path('after_json','segments[2].Cubic.to',axis)} = {path('before_json','segments[2].Cubic.to',axis)}", "implicit-line-closure")
    assert scalar("select json_extract(after_json, '$.segments[1].Arc.bulge') = json_extract(before_json, '$.segments[1].Arc.bulge')", "arc-cubic-join")
    triangle = fixture["cases"][-1]
    db.execute("insert into cases values(?,?,?,?,?)", (triangle["name"], json.dumps(triangle["before"]), None, *triangle["delta"]))
    ax = path("before_json", "segments[0].Line.to", 0)
    ay = path("before_json", "segments[0].Line.to", 1)
    bx = path("before_json", "segments[1].Line.to", 0)
    by = path("before_json", "segments[1].Line.to", 1)
    assert scalar(f"select abs(({ax} * ({by} + dy) - {ay} * ({bx} + dx)) / 2.0) < 1e-9", triangle["name"])
print("SQLite verified mixed arc/cubic anchor shifts, explicit/implicit closure and degenerate triangle")
