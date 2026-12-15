import json,collections,sys
r=json.load(open(sys.argv[1]));by=collections.defaultdict(list)
for x in r:
    if "incoming" in x: by[x["o"]].append(x)
for o,v in by.items():
    f,l=v[0],v[-1];dt=(l["t"]-f["t"])/60
    rate=round((f["incoming"]-l["incoming"])/dt) if dt else None
    eta=round(l["incoming"]/rate) if rate and rate>0 else None
    print(o,"samples",len(v),"minutes",round(dt,1),"incoming",f["incoming"],"->",l["incoming"],"files",f["files"],"->",l["files"],"per min",rate,"eta min",eta,"sync",l["sync"],l["digest"])
