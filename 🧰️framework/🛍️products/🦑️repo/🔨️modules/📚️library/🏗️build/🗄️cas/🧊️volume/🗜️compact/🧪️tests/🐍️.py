import json,sys
v=json.load(open(sys.argv[1],encoding="utf8"))
p=v["policy"]
out=[]
for c in v["cases"]:
    f=c["facts"]
    if f["hostFreeBytes"]-f["hostFloorBytes"]>=p["lowMarginBytes"]:r="roomy"
    elif "lastAtMs" in f and f["nowMs"]-f["lastAtMs"]<p["cooldownSeconds"]*1000:r="cooldown"
    else:r="compact"
    out.append({"wanted":r=="compact","reason":r})
print(json.dumps(out))
