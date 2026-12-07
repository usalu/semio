import sys,os,json
d=sys.argv[1];s=json.load(open(d+"/stage.json"))
for r,_,fs in os.walk(d+"/tree"):
    for f in fs:
        b=open(os.path.join(r,f),"rb").read()
        if b"<<<<<<< stage" in b or b"|||||||" in b and b"\n=======\n" in b:print("MARKERS",f);sys.exit(1)
keep={v for v in s["bases"].values() if v}
for f in os.listdir(d+"/base"):
    if f not in keep:os.remove(d+"/base/"+f)
for h in keep:
    if not os.path.exists(d+"/base/"+h):print("MISSING base",h[:8])
if os.path.exists(d+".conflicts"):os.remove(d+".conflicts")
print("final ok",d)
