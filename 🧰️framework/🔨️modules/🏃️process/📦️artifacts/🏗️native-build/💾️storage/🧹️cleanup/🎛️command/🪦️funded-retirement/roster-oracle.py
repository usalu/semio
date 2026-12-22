import json,pathlib,sys
corpus=json.loads((pathlib.Path(__file__).parent/"🔣️roster.json").read_text(encoding="utf8"))
order=corpus["order"]
def verdict(case):
    wanted={e["name"]:e for e in corpus["expected"] if e["name"] not in case.get("omit",[])}
    rows={}
    for name in case["remaining"]:
        row=dict(wanted.get(name,{"name":name,"kind":"file","device":"1","inode":"99","mode":33152,"size":"1"}))
        if case.get("split")==name:row["device"]="2"
        if case.get("alter")==name:row["inode"]="999"
        rows[name]=row
    if any(n not in wanted or rows[n]!=wanted[n] for n in rows):return "refuse"
    steps=[n for n in order if n in wanted]
    for removed in range(len(steps)+1):
        if set(steps[removed:])==set(rows):return steps[removed] if removed<len(steps) else "done"
    return "refuse"
failed=[c["name"] for c in corpus["cases"] if verdict(c)!=("done" if c["next"] is None else c["next"])]
print("roster oracle: %d cases, %d disagree %s"%(len(corpus["cases"]),len(failed),failed))
sys.exit(1 if failed else 0)
