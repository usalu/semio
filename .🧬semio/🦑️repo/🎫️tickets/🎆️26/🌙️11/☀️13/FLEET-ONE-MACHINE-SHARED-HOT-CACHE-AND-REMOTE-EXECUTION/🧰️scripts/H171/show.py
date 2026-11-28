import sys,json,re
seen={}
for path in sys.argv[1:]:
  for l in open(path):
    r=json.loads(l)
    if r.get("kind")!="ran": continue
    t=r.get("tail") or ""
    i=t.find("=====H171"); j=t.find("=====END")
    for line in t.split("\n"):
        if line.startswith("TRUTH "):
            try: row=json.loads(line[6:])
            except Exception: continue
            seen[(row["profile"],row["variant"],"real" if "real" in r["file"] else "syn")]=row
def f(row):
    d=row.get("dependents") or {}
    dep=" ".join(k[:6]+":"+v.replace("rlib","R").replace("meta","M") for k,v in d.items())
    return "%-5s lowRaw=%d norm=%d rlib=%d mask=%s | %s | fresh=%s reuse=%s correct=%s"%(row["variant"],row.get("lowRmetaRawChanged",-1),row.get("lowRmetaNormChanged",-1),row.get("lowRlibChanged",-1),{True:"chg",False:"same",None:"?"}[row.get("maskedSourceChanged")],dep,str(row.get("fresh"))[:40],str(row.get("reuseRun",row.get("reuse","")))[:40],row.get("reuseCorrect"))
for k in sorted(seen): 
    if k[0]!=getattr(sys,"_p",None): print("==",k[0],k[2]); sys._p=k[0]
    print(f(seen[k]))
