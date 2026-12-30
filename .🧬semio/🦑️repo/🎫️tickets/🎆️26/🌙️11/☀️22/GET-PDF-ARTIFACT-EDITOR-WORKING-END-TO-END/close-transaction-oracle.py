import json
import pathlib
import sqlite3

data = json.loads(pathlib.Path(__file__).with_name("close-transaction-vectors.json").read_text(encoding="utf-8"))
for case in data["cases"]:
    db = sqlite3.connect(":memory:", isolation_level=None)
    db.executescript("""
      CREATE TABLE state(phase TEXT, outcome TEXT, saved INTEGER, sealed INTEGER, blank INTEGER, live TEXT, captured TEXT, cleanup TEXT);
      CREATE TABLE resource(kind TEXT PRIMARY KEY, value TEXT NOT NULL);
      INSERT INTO resource VALUES ('program','original'),('attachment','original'),('other','unchanged');
    """)
    token = json.dumps(data["owner"], sort_keys=True, ensure_ascii=False)
    db.execute("INSERT INTO state VALUES ('idle','pending',?,0,0,?,NULL,'none')", (int(case["saved"]),token))
    def state():
        return db.execute("SELECT phase,outcome,saved,sealed,blank,live,captured,cleanup FROM state").fetchone()
    def finish(outcome):
        db.execute("UPDATE state SET phase='idle',outcome=?,sealed=0,captured=NULL", (outcome,))
    for event in case["events"]:
        phase,outcome,saved,sealed,blank,live,captured,cleanup = state()
        if event == "cleanup-fail":
            assert cleanup == "pending"
            continue
        if event == "cleanup-ok":
            assert cleanup == "pending"
            db.execute("UPDATE state SET cleanup='complete',sealed=0,captured=NULL")
            continue
        if event == "other-change":
            db.execute("UPDATE resource SET value='updated' WHERE kind='other'")
            continue
        if event == "replace":
            successor=json.loads(live)
            successor.update(handle="handle-B",client="client-B",document="document-B")
            db.execute("BEGIN")
            db.execute("UPDATE state SET live=?", (json.dumps(successor,sort_keys=True,ensure_ascii=False),))
            db.execute("UPDATE resource SET value='successor' WHERE kind IN ('program','attachment')")
            db.execute("COMMIT")
            continue
        if event == "revision-change":
            successor=json.loads(live); successor["revision"]="cd"*32
            db.execute("UPDATE state SET live=?", (json.dumps(successor,sort_keys=True,ensure_ascii=False),))
            continue
        if event.endswith("-change"):
            key=event[:-7]
            successor=json.loads(live)
            successor[key]=8 if key == "instance" else {"space":"space-B","document":"document-A"} if key == "scope" else "other-"+key
            db.execute("UPDATE state SET live=?", (json.dumps(successor,sort_keys=True,ensure_ascii=False),))
            continue
        if event == "start":
            if phase == "idle" and outcome == "pending":
                db.execute("UPDATE state SET phase='quiesce',captured=live")
            continue
        if event == "abort":
            if phase != "idle": finish("aborted")
            continue
        assert phase != "idle", (case["name"],event)
        if live != captured:
            finish("stale")
            continue
        if event == "quiesce":
            assert phase == "quiesce"
            db.execute("UPDATE state SET phase='inspect',sealed=1")
        elif event == "inspect":
            assert phase == "inspect"
            db.execute("UPDATE state SET phase=CASE WHEN saved THEN 'prepare' ELSE 'flush' END")
        elif event == "flush-ok":
            assert phase == "flush"
            db.execute("UPDATE state SET saved=1,phase='prepare'")
        elif event == "flush-fail":
            assert phase == "flush"
            db.execute("UPDATE state SET phase='decision'")
        elif event == "keep":
            assert phase == "decision"
            finish("kept")
        elif event == "discard":
            assert phase == "decision"
            db.execute("UPDATE state SET phase='prepare'")
        elif event == "prepare-ok":
            assert phase == "prepare"
            db.execute("UPDATE state SET phase='ready'")
        elif event == "prepare-fail":
            assert phase == "prepare"
            finish("failed")
        elif event == "publish-fail":
            assert phase == "ready"
            finish("failed")
        elif event == "commit":
            assert phase == "ready" and sealed
            db.execute("BEGIN")
            db.execute("UPDATE resource SET value='none' WHERE kind IN ('program','attachment')")
            db.execute("UPDATE state SET blank=1,phase='idle',outcome='closed',cleanup='pending'")
            db.execute("COMMIT")
        else:
            raise AssertionError(event)
        resources=dict(db.execute("SELECT kind,value FROM resource"))
        assert resources["program"] == resources["attachment"], case["name"]
    phase,outcome,saved,sealed,blank,_,_,cleanup = state()
    resources=dict(db.execute("SELECT kind,value FROM resource"))
    actual={"outcome":outcome,"program":resources["program"],"attachment":resources["attachment"],"other":resources["other"],"blank":bool(blank),"saved":bool(saved),"active":phase!="idle","sealed":bool(sealed),"cleanup":cleanup}
    assert actual == case["expected"], (case["name"],actual,case["expected"])
    db.close()
print(f"SQLite oracle: {len(data['cases'])} close interleavings passed")
