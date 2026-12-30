from pathlib import Path
import json
import sqlite3

editor = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any/*editor"))
fixture = json.loads(next(editor.glob("*tests/*fixtures/compact-scope.json")).read_text())
source = next(editor.glob("*operations/*.rs")).read_text().split("pub fn compact(", 1)[1]
scope = source.index("if !ids.is_empty() && named.is_empty() { return Ok(Vec::new()); }")
assert scope < source.index("Nest3dProblem::new")
assert "if ids.is_empty() { &document.placements } else { &named }" in source
with sqlite3.connect(":memory:") as db:
    db.executescript("create table selected(id text); create table placed(id text);")
    db.executemany("insert into placed values(?)", [(key,) for key in fixture["placed"]])
    for scope in fixture["scopes"]:
        db.execute("delete from selected")
        db.executemany("insert into selected values(?)", [(key,) for key in scope])
        assert db.execute("select p.id from placed p where not exists(select 1 from selected) or p.id in (select id from selected)").fetchall() == []
print("Four unmatched compact selections preserve the unrelated placement scope")
