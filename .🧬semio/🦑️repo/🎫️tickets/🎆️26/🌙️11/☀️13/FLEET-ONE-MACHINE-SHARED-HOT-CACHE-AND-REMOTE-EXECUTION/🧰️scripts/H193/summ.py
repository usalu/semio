"""usage: summ.py <generated-dir> <run> : one line per result json of the run (map name, origin, status, pass/fail) and the failing tail"""
import json,sys,glob,re,os
G,run=sys.argv[1:3]
maps={}
mp=os.path.join(G,run+".map")
if os.path.exists(mp):
    for l in open(mp):
        a=l.strip().split(" ",1)
        if len(a)==2: maps[a[0]]=a[1].split("library/")[-1][:90]
lp=[os.path.join(G,run+ext) for ext in (".list",".full",".files")];fl=[l.strip() for l in open(next(p for p in lp if os.path.exists(p)))]
rows=[]
for p in sorted(glob.glob(os.path.join(G,run+"-*.json")),key=lambda x:int(re.search(r"-(\d+)\.json$",x).group(1))):
    i=int(re.search(r"-(\d+)\.json$",p).group(1));f=fl[i-1] if i<=len(fl) else "?"
    tid=f.split("/")[-2] if "/" in f else "?"
    try: j=json.load(open(p))
    except Exception: rows.append((i,tid,maps.get(tid,""),"pending/empty",0,0,"")); continue
    if j.get("kind")!="ran": rows.append((i,tid,maps.get(tid,""),j.get("kind","?")+" "+str(j.get("reason",""))[:40],0,0,"")); continue
    r=(j["result"]["files"] or [{}])[0]
    rows.append((i,tid,maps.get(tid,""),r.get("status"),r.get("pass"),r.get("fail"),(r.get("tail") or "")[-int(os.environ.get("TAIL","0")):] if (r.get("fail") and int(os.environ.get("TAIL","0"))>0) else ""))
for r in rows: print(r[0],r[1],r[3],r[4],r[5],r[2]); 
for r in rows:
    if r[6]: print("---",r[1],r[2]);print(r[6])
