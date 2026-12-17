import json,sys
rows=json.load(sys.stdin)
out=[]
for row in rows:
    total,kept=0,[]
    for index,size in enumerate(row["sizes"]):
        if row["limitBytes"] is not None and total+size>row["limitBytes"]:break
        total+=size;kept.append(index)
    out.append(kept)
print(json.dumps(out))
