import json
import pathlib
import sqlite3

fixture = pathlib.Path(__file__).with_name("focused-document-owner-vectors.json")
cases = json.loads(fixture.read_text(encoding="utf-8"))["cases"]
for case in cases:
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE entry(k TEXT, token TEXT, handle TEXT, plugin TEXT, instance INTEGER, app TEXT, controller TEXT, doc TEXT, client TEXT, space TEXT, scopedoc TEXT)")
    db.execute("INSERT INTO entry VALUES ('runtime','e1','h1','pdf',7,'editor','controller','doc','client','space','doc')")
    focus = {"plugin": "pdf", "instance": 7, "app": "editor", "controller": "controller", "handle": "h1"}
    mutation = case["mutation"]
    if mutation == "unrelated-owner":
        db.execute("INSERT INTO entry VALUES ('other','e2','h1','other',7,'editor','controller','doc','client','space','doc')")
    elif mutation == "replacement-same-values":
        db.execute("UPDATE entry SET token='e2'")
    elif mutation == "client-change":
        db.execute("UPDATE entry SET client='other'")
    elif mutation == "document-change":
        db.execute("UPDATE entry SET doc='other'")
    elif mutation == "scope-change":
        db.execute("UPDATE entry SET space='other'")
    elif mutation == "focus-plugin":
        focus["plugin"] = "other"
    elif mutation == "focus-app":
        focus["app"] = "other"
    elif mutation == "focus-controller":
        focus["controller"] = "other"
    elif mutation == "focus-instance":
        focus["instance"] = 8
    elif mutation == "handle-change":
        focus["handle"] = "h2"
    elif mutation == "ambiguous-instance":
        db.execute("INSERT INTO entry VALUES ('other','e2','h1','pdf',7,'other','controller','doc','client','space','doc')")
    elif mutation == "entry-removed":
        db.execute("DELETE FROM entry")
    elif mutation == "scope-document-change":
        db.execute("UPDATE entry SET scopedoc='other'")
    elif mutation == "entry-controller-change":
        db.execute("UPDATE entry SET controller='other'")
    elif mutation == "entry-app-change":
        db.execute("UPDATE entry SET app='other'")
    elif mutation == "entry-instance-change":
        db.execute("UPDATE entry SET instance=8")
    elif mutation == "entry-plugin-change":
        db.execute("UPDATE entry SET plugin='other'")
    elif mutation == "runtime-rename":
        db.execute("UPDATE entry SET k='other-runtime'")
    elif mutation == "duplicate-other-handle":
        db.execute("INSERT INTO entry VALUES ('other','e2','h2','pdf',7,'editor','controller','doc','client','space','doc')")
    elif mutation != "same":
        raise AssertionError(mutation)
    count = db.execute("SELECT COUNT(*) FROM entry WHERE plugin=? AND instance=?", (focus["plugin"],focus["instance"])).fetchone()[0]
    exact = db.execute("SELECT COUNT(*) FROM entry WHERE k='runtime' AND token='e1' AND handle=? AND plugin=? AND instance=? AND app=? AND controller=? AND doc='doc' AND client='client' AND space='space' AND scopedoc='doc'", (focus["handle"],focus["plugin"],focus["instance"],focus["app"],focus["controller"])).fetchone()[0]
    assert (count == 1 and exact == 1) == case["current"], case
    db.close()
print(f"SQLite independent focused-owner oracle: {len(cases)} cases passed")
