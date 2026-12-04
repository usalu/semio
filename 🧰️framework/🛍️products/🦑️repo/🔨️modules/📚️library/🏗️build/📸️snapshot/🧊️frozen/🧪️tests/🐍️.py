import hashlib,json,sqlite3,sys

def decision(frozen,after,live):
    if after==frozen:
        return "keep"
    if after is None:
        return "removed"
    if live==frozen:
        return "adopt"
    return "same" if live==after else "conflict"

def verdict(frozen,live,adopted):
    changed=sorted((p for p in frozen if live.get(p)!=frozen[p] and not (p in adopted and adopted[p]==live.get(p))),key=lambda p:p.encode("utf-8"))
    return {"kind":"void" if changed else "valid","changed":changed}

fixture=json.load(open(sys.argv[1],encoding="utf-8"))
db=sqlite3.connect(":memory:")
db.execute("create table donors(name,time,open,held)")
db.executemany("insert into donors values(:name,:time,:open,:held)",fixture["donors"])
donor=db.execute("select name from donors where not open and not held order by time desc limit 1").fetchone()[0]
recorded=fixture["recorded"]
def digest(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest() if text is not None else None
recorded_hashes=lambda key:{p:digest(recorded[key].get(p)) for p in set(recorded["used"])}
observed=verdict(recorded_hashes("frozen"),recorded_hashes("live"),{k:digest(v) for k,v in recorded["adopted"].items()})
print(json.dumps({"donor":donor,"recorded":observed,"decisions":[decision(c["frozen"],c["after"],c["live"]) for c in fixture["decisions"]],"verdicts":[verdict(c["frozen"],c["live"],c["adopted"]) for c in fixture["verdicts"]]},ensure_ascii=False))
