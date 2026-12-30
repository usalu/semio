"""🔮️ Independent model of when a machine takes a claim and waits, over `claim-loop-vectors.json`: prints the claims, the waits and whether it left for want of room."""
import json,sys
def roomed(v):
    claims=awaits=0;pick=lambda rows,i:rows[min(i,len(rows)-1)]
    for turn in range(100):
        if pick(v["rooms"],turn) is not True:return {"claims":claims,"awaits":awaits,"left":True}
        claims+=1
        if pick(v["claims"],claims-1)=="granted":return {"claims":claims,"awaits":awaits,"left":False}
        awaits+=1
data=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps([roomed(v) for v in data["room"]]))
