import json,sys
v=json.load(open(sys.argv[1],encoding="utf8"))
p=v["policy"]
out=[]
for c in v["cases"]:
    f=c["facts"]
    room=max(0,min(f["volumeFreeBytes"],f["hostFreeBytes"]-f["hostFloorBytes"]))
    kept=room*(10000-p["headroomBasisPoints"])//10000
    out.append(min(p["maximumBytes"],max(p["minimumBytes"],f["usedBytes"]+kept)))
print(json.dumps({"sizes":out}))
