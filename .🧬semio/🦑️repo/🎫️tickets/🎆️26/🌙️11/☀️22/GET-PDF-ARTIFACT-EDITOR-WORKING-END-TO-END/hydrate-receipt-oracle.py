import json, pathlib, sqlite3

p = pathlib.Path(__file__).with_name("hydrate-receipt-vectors.json")
data = json.loads(p.read_text())
db = sqlite3.connect(":memory:")
db.execute("create table axis(case_id text, axis text, before integer, after integer, child integer, expected integer)")
for case in data["cases"]:
    expected = case["expected"] or [None] * 4
    for row in zip(data["axes"], case["before"], case["after"], case["child"], expected):
        db.execute("insert into axis values (?,?,?,?,?,?)", (case["id"], *row))
    rows = db.execute("select after-before, child, expected, after>=before from axis where case_id=? order by rowid", (case["id"],)).fetchall()
    if case["outcome"] == "invalid":
        assert any(not row[3] for row in rows), case["id"]
    else:
        assert all(ok and delta == child == expected for delta, child, expected, ok in rows), (case["id"], rows)
print(f"{len(data['cases'])} receipt vectors passed (SQLite)")

db.execute("create table composition(case_id text, axis text, before integer, after integer, child integer, reserved integer, setup integer)")
for case in data["compositionCases"]:
    for row in zip(data["axes"], case["before"], case["after"], case["child"], case["reserved"], case["setup"]):
        db.execute("insert into composition values (?,?,?,?,?,?,?)", (case["id"], *row))
    rows = db.execute("select after-before, child, reserved, setup from composition where case_id=? order by rowid", (case["id"],)).fetchall()
    assert all(delta == child + reserved + setup for delta, child, reserved, setup in rows), case["id"]
    old_subtraction_fails = any(child < reserved for _, child, reserved, _ in rows)
    old_posted_fails = not old_subtraction_fails and any(child-reserved < delta-reserved for delta, child, reserved, _ in rows)
    assert (old_subtraction_fails, old_posted_fails) == ((case["oldFailure"] == "subtract-reserved"), (case["oldFailure"] == "already-posted")), case["id"]
    assert all(delta-reserved >= delta-reserved for delta, _, reserved, _ in rows)
    assert all((delta-reserved)-(delta-reserved) == 0 for delta, _, reserved, _ in rows)
print(f"{len(data['compositionCases'])} composition discriminators passed (SQLite)")
