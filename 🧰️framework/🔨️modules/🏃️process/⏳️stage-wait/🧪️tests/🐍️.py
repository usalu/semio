import json,sys
out=[]
for c in json.loads(sys.argv[1])["cases"]:
    arm=c["armAfterMs"]
    stall=c["bodyMs"]==0
    if c["abortAfterMs"] and stall: o="cancelled"
    elif stall: o="stalled"
    else: o="stalled" if c["bodyMs"]>arm+c["deadlineMs"] else "done"
    out.append(o)
print(json.dumps(out))
