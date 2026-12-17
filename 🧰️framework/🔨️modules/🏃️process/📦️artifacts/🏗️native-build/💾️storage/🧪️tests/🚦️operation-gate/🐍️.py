import json,sys
out=[]
for c in json.loads(sys.argv[1])["cases"]:
    if c["hold"] and c["tops"]>c["limit"]:
        out.append({"outcome":"cancelled" if c["cancel"] else "stalled","legacy":"stalled"})
    else:
        out.append({"outcome":"completed","legacy":"deadlock" if c["depth"]>0 and c["tops"]>=c["limit"] else "completed"})
print(json.dumps(out))
