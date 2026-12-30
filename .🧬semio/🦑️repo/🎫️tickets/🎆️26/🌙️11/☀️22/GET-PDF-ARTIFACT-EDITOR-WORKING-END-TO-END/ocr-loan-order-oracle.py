import json, pathlib, sqlite3
f = json.loads(pathlib.Path(__file__).with_name("ocr-loan-order-cases.json").read_text())
for case in f["cases"]:
    db = sqlite3.connect(":memory:")
    db.execute("create table chunks(seq integer primary key, start integer, size integer)")
    db.executemany("insert into chunks values(?,?,?)", [(i,c["offset"],len(c["bytes"])) for i,c in enumerate(case["chunks"])])
    errors = db.execute("select count(*) from chunks c where size=0 or size>? or start != coalesce((select sum(size) from chunks p where p.seq<c.seq),0)", (f["limit"],)).fetchone()[0]
    assert (errors == 0) == case["accepted"], case["name"]
    db.close()
print(f"{len(f['cases'])} ordered chunk cases passed")
