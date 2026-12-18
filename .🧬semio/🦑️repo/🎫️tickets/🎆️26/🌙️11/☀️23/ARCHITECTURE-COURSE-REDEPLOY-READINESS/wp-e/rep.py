import json,sys
for l in open(sys.argv[1]):
    d=json.loads(l)
    print(d["tag"],d["step"], {k:d.get(k) for k in ("bubble","mode","side","target","targetVisible","overlapsTarget","overlapsControls","inViewport","bodyScrolls")}, d.get("buttons"))
