import json, sqlite3, sys
from pathlib import Path
fixture=json.loads(Path(__file__).with_name("gbxml-name-memo-fixture.json").read_text())
actual=json.loads(Path(sys.argv[1]).read_text())
def base(parts):
    if parts is None: return None
    def normalize(kind,text):
        return "".join("_" if kind=="name" and not (c.isascii() and (c.isalnum() or c in "_.-")) else "" if kind=="label" and ord(c)<32 and c not in "\t\n\r" else c for c in text)
    return "".join(normalize(kind,text) for kind,text in parts)
def original(inputs):
    db=sqlite3.connect(":memory:");db.execute("create table allocated(name text primary key)");out=[];probes=0
    for item in inputs:
        name=base(item)
        if name is None: out.append(None);continue
        n=1
        while True:
            candidate=name+("" if n==1 else "-"+str(n));probes+=1
            row=db.execute("insert or ignore into allocated values (?) returning name",(candidate,)).fetchone()
            if row: out.append(row[0]);break
            n+=1
    return out,probes
for case,got in zip(fixture["cases"],actual["cases"],strict=True):
    want,steps=original(case["inputs"]);assert got["name"]==case["name"] and got["out"]==want==case["expected"]
r=fixture["repetition"];inputs=[[["text","opening-"],["name",b]] for _ in range(r["repeat"]) for b in r["bases"]];want,steps=original(inputs);got=actual["repetition"];assert got["out"]==want;assert got["probes"]==len(inputs) and steps==len(r["bases"])*r["repeat"]*(r["repeat"]+1)//2
print("SQLite parity:", len(fixture["cases"]), "cases,", len(inputs), "repeated names,", steps, "baseline vs", got["probes"], "memo probes")
