"""🪟️ Checks the CAD pane address fixture with SQLite’s relational window lookup."""
import json
from pathlib import Path
import sqlite3

root = Path(__file__).resolve().parents[7]
fixture = root / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/👁️view-model/🔣️pane-address.json"
corpus = json.loads(fixture.read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    db.execute("create table windows (id text primary key, pane text not null)")
    db.executemany("insert into windows values (:id, :pane)", corpus["windows"])
    for row in corpus["cases"]:
        observed, = db.execute(
            """
            with token as (
                select :surface like 'window:%' as qualified,
                       case when :surface like 'window:%' then substr(:surface, 8) else :surface end as named
            ),
            wanted as (select windows.id from windows join token on token.named = windows.id)
            select case
                when exists (select 1 from wanted where id = :invoking) then :invoking
                when exists (select 1 from wanted) then 'pane-mismatch'
                when (select qualified from token) then 'pane-unknown'
                when :surface = 'cad.play.scene3d/' || (select pane from windows where id = :invoking) then :invoking
                else 'pane-unknown' end
            """,
            {**row, "invoking": corpus["invokingWindow"]},
        ).fetchone()
        assert observed == row["outcome"], (row, observed)
    placement = corpus["placement"]
    pane, foreign_pane = db.execute(
        "select (select pane from windows where id = ?), (select pane from windows where id = ?)",
        (corpus["invokingWindow"], placement["foreignWindow"]),
    ).fetchone()
    assert pane == foreign_pane == placement["pane"]
    assert corpus["invokingWindow"] != placement["foreignWindow"]

asset = fixture.parents[4] / "📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions/🛡️placeWall.json"
wall = json.loads(asset.read_text(encoding="utf-8"))
assert wall["id"] == placement["interaction"]
machine = wall["machine"]
states = {state["name"]: state for state in machine["states"]}
with sqlite3.connect(":memory:") as db:
    def target(state, event):
        return db.execute(
            "select json_extract(t.value, '$.target') from json_each(?) e, json_each(json_extract(e.value, '$.transitions')) t where json_extract(e.value, '$.event') = ?",
            (json.dumps(states[state]["on"]), event),
        ).fetchone()[0]
    assert target(target(machine["initial"], "start"), "pointer.down") == placement["afterFirstPoint"]
print(f"SQLite agrees with all {len(corpus['cases'])} pane addresses and the first Place Wall transition.")

