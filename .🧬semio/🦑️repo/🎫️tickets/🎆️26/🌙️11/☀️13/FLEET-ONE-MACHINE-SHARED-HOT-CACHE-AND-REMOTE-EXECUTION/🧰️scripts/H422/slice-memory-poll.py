import json,time,sys
S="/Users/Shared/semio-store/v1/origins/"
origins=sys.argv[1].split(",");until=time.time()+float(sys.argv[2]);last={}
while time.time()<until:
    for o in origins:
        try:
            d=json.load(open(S+o+"/slice-memory.json"))
        except Exception: continue
        if last.get(o)==d["atMs"]: continue
        last[o]=d["atMs"]
        top=sorted(d.get("collections",[]),key=lambda c:-c["estimatedBytes"])[:3]
        print(json.dumps({"o":o,"t":round(d["atMs"]/1000),"up":d["uptimeSeconds"],"phase":d["phase"]["name"][:70],"done":d["phase"].get("done"),"total":d["phase"].get("total"),"rss":d["memory"]["rss"],"heap":d["memory"]["heapUsed"],"ext":d["memory"]["external"],"fp":d.get("footprintMegabytes"),"objs":d.get("heap",{}).get("objectCount"),"top":[(c["name"][:40],round(c["estimatedBytes"]/1e6)) for c in top]}),flush=True)
    time.sleep(10)
