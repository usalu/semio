import json, pathlib, sqlite3

rows = json.loads(pathlib.Path(__file__).with_name("state-successor-cases-dec13.json").read_text())["cases"]
for row in rows:
    x = row["input"]
    s, o, c = x["source"], x["observed"], x["candidate"]
    db = sqlite3.connect(":memory:")
    db.execute("create table authority (writer integer, parent text, child text, backing text, allocation text, seq integer, empty_before integer, empty_after integer)")
    db.execute("insert into authority values (?,?,?,?,?,?,?,?)", (x["writer"], o["parent"], o["child"], o["backing"], o["allocation"], o["sequence"], x["emptyBefore"], x["emptyAfter"]))
    db.execute("create table progress (successor integer not null, physical integer not null, charged integer not null)")
    db.execute("insert into progress values (0,0,1)")
    def run(writer, stop):
        ok = db.execute("select count(*) from authority where writer=? and writer=1 and parent=? and child=? and backing=? and allocation=? and seq=? and empty_before=1 and empty_after=1", (writer, s["parent"], s["child"], s["backing"], s["allocation"], s["sequence"])).fetchone()[0]
        ok = ok and c["durable"] and (c["source"], c["allocation"], c["sequence"]) == (s["backing"], s["allocation"], s["sequence"])
        if not ok: return "refused"
        db.execute("update progress set successor=1")
        if stop == "successor": return "retry"
        db.execute("update progress set physical=1 where successor=1")
        if stop == "physical": return "retry"
        db.execute("update progress set charged=0 where successor=1 and physical=1")
        return "retired"
    assert run(x["writer"], x["stop"]) == row["expected"], row["name"]
    state = db.execute("select * from progress").fetchone()
    if row["expected"] == "refused": assert state == (0,0,1), row["name"]
    elif row["expected"] == "retry":
        assert state[0] and state[2], row["name"]
        assert run(False,"none") == "refused" and db.execute("select * from progress").fetchone() == state
        assert run(True,"none") == "retired"
    if row["expected"] != "refused": assert db.execute("select * from progress").fetchone() == (1,1,0), row["name"]
    db.close()
print(f"SQLite oracle: {len(rows)} state successor cases passed")
