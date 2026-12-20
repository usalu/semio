import json,sys
doc=json.load(open(sys.argv[1],encoding="utf8"))
out=[]
for row in doc["rows"]:
    best=None
    for ticket in row["tickets"]:
        parts=ticket["name"].split("-",2)
        if len(parts)!=3 or len(parts[0])!=10 or len(parts[1])!=7:
            continue
        try:
            arrival,pid=int(parts[0],36),int(parts[1],36)
        except ValueError:
            continue
        if pid==row["own"] or pid not in row["alive"]:
            continue
        if row["requested"]=="shared" and ticket["mode"]=="shared":
            continue
        key=(arrival,ticket["name"])
        if best is None or key<best[0]:
            best=(key,pid,arrival)
    out.append(None if best is None else {"pid":best[1],"heldSeconds":max(0,(row["now"]-best[2])//1000)})
print(json.dumps(out))
