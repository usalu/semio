import json,glob,os,time,sys
out=sys.argv[1];last=""
while True:
    fs=sorted(glob.glob("/Users/ueli/Documents/semio/.cache/f/ready/slice/*/slice-memory.json"),key=os.path.getmtime)
    if fs:
        try:
            d=json.load(open(fs[-1]));ph=d["phase"]["name"][:60]
            cols=sorted(d.get("collections",[]),key=lambda c:-c["estimatedBytes"])[:6]
            row={"t":int(time.time()),"pid":d["pid"],"phase":ph,"done":d["phase"].get("done"),"guardMB":d["guard"]["megabytes"],"heap":d["heap"]["heapMegabytes"],"ext":d["heap"]["extraMegabytes"],"top":[(c["name"][:50],round(c["estimatedBytes"]/1e6)) for c in cols],"caches":d.get("sources",{}).get("caches")}
            s=json.dumps(row)
            if s!=last: open(out,"a").write(s+"\n");last=s
        except Exception as e: pass
    time.sleep(20)
