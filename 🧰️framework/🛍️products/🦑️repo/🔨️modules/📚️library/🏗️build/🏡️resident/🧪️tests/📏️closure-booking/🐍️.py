import json,math,sys
out=[]
for c in json.load(sys.stdin):
    p=c["projects"]
    if p is not None and p>0 and c["perProject"]>0:
        out.append(max(c["floor"],math.ceil(c["base"]+p*c["perProject"])))
    else:
        out.append(c["fallback"])
print(json.dumps(out))
