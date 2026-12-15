import json,glob,sys,os
S="/Users/Shared/semio-store/v1/origins"
pats=sys.argv[1:]
rows=[]
for f in glob.glob(S+"/*/segments/*.jsonl"):
    o=f.split("/")[-3]
    for l in open(f,encoding="utf8",errors="replace"):
        if not any(p in l for p in pats): continue
        try:e=json.loads(l)
        except: continue
        if any(e.get("path","").endswith(p) for p in pats): rows.append((e["hlc"],o,e.get("operation"),e.get("path"),e.get("sha256"),e.get("bytes")))
for r in sorted(rows):
    b=r[4]; ex=os.path.exists(f"/Users/Shared/semio-store/v1/blobs/{b[:2]}/{b}") if b else None
    print(r[0],r[1],r[2],r[4] and r[4][:8],r[5],"blob" if ex else "NOBLOB",r[3][-110:])
