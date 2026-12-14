from pathlib import Path
import json, sqlite3
vectors = json.loads(Path(__file__).with_name("ifc-issued-sweep-writer-order.vectors.json").read_text())

def reference(events):
    sweep = run = effects = 0
    bound = None
    results = []
    for kind, subject, ordinal, source, grant in events:
        if (bound is not None and source != bound) or subject != sweep or ordinal != run:
            results.append("refused")
        elif not grant:
            results.append("pending")
        elif kind == "run":
            bound = source
            run += 1
            effects += 1
            results.append("written")
        else:
            bound = source
            sweep += 1
            run = 0
            results.append("complete")
    return [sweep, run, effects, results]

def relational(events):
    db = sqlite3.connect(":memory:")
    db.execute("create table state (sweep integer, run integer, effects integer, source text)")
    db.execute("insert into state values (0,0,0,null)")
    results = []
    for kind, subject, ordinal, source, grant in events:
        outcome = db.execute("select case when (state.source is not null and ? != state.source) or ? != sweep or ? != run then 'refused' when not ? then 'pending' when ? = 'run' then 'written' else 'complete' end from state", (source, subject, ordinal, grant, kind)).fetchone()[0]
        if outcome == "written":
            db.execute("update state set run = run + 1, effects = effects + 1, source = ?", (source,))
        if outcome == "complete":
            db.execute("update state set sweep = sweep + 1, run = 0, source = ?", (source,))
        results.append(outcome)
    return [*db.execute("select sweep, run, effects from state").fetchone(), results]

for vector in vectors:
    expected = vector["result"]
    assert reference(vector["events"]) == expected, vector["name"]
    assert relational(vector["events"]) == expected, vector["name"]
print(f"{len(vectors)} state/order vectors passed reference and SQLite")
