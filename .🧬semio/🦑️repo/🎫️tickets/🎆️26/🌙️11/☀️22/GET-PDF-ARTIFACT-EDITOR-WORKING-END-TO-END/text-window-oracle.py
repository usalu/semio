import json,sqlite3
from pathlib import Path
data=json.loads(Path(__file__).with_name("text-window-cases.json").read_text())
db=sqlite3.connect(":memory:")
db.execute("create table objects(page text, ordinal integer, id text, hidden integer, link integer)")
for page in data["pages"]:
    db.executemany("insert into objects values(?,?,?,?,?)",[(page["id"],i,o["id"],o["hidden"],o["link"]) for i,o in enumerate(page["objects"])])
    rows=db.execute("select id,link from objects where page=? and not hidden order by ordinal",(page["id"],)).fetchall()
    assert len(rows)==len([o for o in page["objects"] if not o["hidden"]])
    assert [r[0] for r in rows if r[1]]==[o["id"] for o in page["objects"] if o["link"] and not o["hidden"]]
    if page["id"]=="dense": assert len(rows)+sum(r[1] for r in rows)+4>103
    else: assert len(rows)==0
observed=json.loads((Path(__file__).parent/"🗑️generated/text-window/observed.json").read_text())
for result in observed:
    rows=db.execute("select id,link from objects where page=? and not hidden order by ordinal",(result["page"],)).fetchall()
    actions=[{"kind":"select","object":"p0:paper"}]
    for id,link in rows:
        actions.append({"kind":"select","object":id})
        if link: actions.append({"kind":"follow","object":id})
    assert result["actions"]==actions
    assert result["total"]==4+len(rows)+sum(link for _,link in rows)
print("SQLite independent ordering and action oracle:",len(observed),"projections passed")
