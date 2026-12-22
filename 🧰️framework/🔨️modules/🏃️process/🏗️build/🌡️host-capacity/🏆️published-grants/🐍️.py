import json,re,sys
rules=json.load(open(sys.argv[1]))
pattern=re.compile(rules["labelPattern"])
def label(value):
    return value if value is not None and len(value)<=rules["labelMaximumCharacters"] and pattern.fullmatch(value) else None
def build(case):
    now=case["nowMs"];rows=sorted(case["rows"],key=lambda r:(-r["booked"],r["id"]))
    top=[]
    for r in rows[:rules["maximumRows"]]:
        row={"operation":r["operation"][:64]}
        l=label(r.get("label"))
        if l is not None:row["label"]=l
        row.update({"priority":(r.get("priority") or rules["unknown"])[:32],"bookedMegabytes":r["booked"],"reservedMegabytes":round(r["reservedMegabytes"]),"observedMegabytes":None if r["observedMegabytes"] is None else round(r["observedMegabytes"]),"ageSeconds":max(0,round((now-r["admittedAtMs"])/1000)),"ownerAlive":r["alive"]})
        top.append(row)
    return {"count":len(rows),"bookedMegabytes":sum(r["booked"] for r in rows),"top":top}
print(json.dumps([build(c) for c in json.load(sys.stdin)]))
