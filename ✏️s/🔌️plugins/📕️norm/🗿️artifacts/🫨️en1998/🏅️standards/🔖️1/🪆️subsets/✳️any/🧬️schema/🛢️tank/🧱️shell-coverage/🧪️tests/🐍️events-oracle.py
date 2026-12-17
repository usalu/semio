import json
import sqlite3
import sys

for case in json.load(open(sys.argv[1], encoding="utf-8")):
    db = sqlite3.connect(":memory:")
    db.execute("pragma foreign_keys=on")
    db.executescript("create table assessment(id text primary key, tank text, scope text, height real, source text); create table section(assessment text references assessment(id) on delete cascade, id text, payload text, primary key(assessment,id));")
    accepted = True
    for event in case["events"]:
        try:
            if event["mutation"] == "openTankShellAssessment":
                assert not event["assessment"]["sections"]
                row = event["assessment"]
                db.execute("insert into assessment values (?,?,?,?,?)", (row["id"], row["tankId"], row["scope"], row["heightM"], row["rosterSource"]))
            elif event["mutation"] == "recordTankShellBasis":
                assert db.execute("update assessment set tank=?,scope=?,height=? where id=?", (event["tankId"], event["scope"], event["heightM"], event["assessmentId"])).rowcount == 1
            elif event["mutation"] == "recordTankShellRosterEvidence":
                assert db.execute("update assessment set source=? where id=?", (event["source"], event["assessmentId"])).rowcount == 1
            elif event["mutation"] == "documentTankShellSection":
                db.execute("insert into section values (?,?,?) on conflict(assessment,id) do update set payload=excluded.payload", (event["assessmentId"], event["section"]["id"], json.dumps(event["section"])))
            elif event["mutation"] == "withdrawTankShellSection":
                assert db.execute("delete from section where assessment=? and id=?", (event["assessmentId"], event["sectionId"])).rowcount == 1
            elif event["mutation"] == "withdrawTankShellAssessment":
                assert db.execute("delete from assessment where id=?", (event["assessmentId"],)).rowcount == 1
            else:
                raise AssertionError(event["mutation"])
        except (sqlite3.IntegrityError, AssertionError):
            accepted = False
            break
    actual = (db.execute("select count(*) from assessment").fetchone()[0], db.execute("select count(*) from section").fetchone()[0], accepted)
    expected = (case["assessments"], case["sections"], case["accepted"])
    assert actual == expected, (case["id"], actual, expected)
    if "scope" in case:
        assert db.execute("select scope,source from assessment").fetchone() == (case["scope"], case["source"])
    if "thickness" in case:
        assert json.loads(db.execute("select payload from section").fetchone()[0])["thicknessM"] == case["thickness"]
    print(case["id"], *actual)
