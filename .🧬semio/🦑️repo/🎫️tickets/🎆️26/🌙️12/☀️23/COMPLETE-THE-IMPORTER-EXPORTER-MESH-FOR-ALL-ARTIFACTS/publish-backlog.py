"""📤️ Counts recent local files that this Mac has not published; --touch makes the replica look again at files it has no record of from the last hour, at most 48 new ones per call; its own stale check still decides. Usage, from the repository root: publish-backlog.py [--touch] [--list]"""
import hashlib,json,os,time,collections,subprocess
root=os.getcwd();st="/Volumes/semio-store/v1/origins";last={}
for o in os.listdir(st):
    f=f"{st}/{o}/segments"
    if not os.path.isdir(f): continue
    for e in os.scandir(f):
        if e.name.startswith("._") or e.stat().st_mtime<time.time()-30*3600: continue
        for l in open(e.path,encoding="utf8",errors="ignore"):
            try:r=json.loads(l)
            except ValueError:continue
            p=r.get("path")
            if isinstance(p,str) and p.startswith(("✏️s/","🧰️framework/","🌎️hub/")):
                if p not in last or r["hlc"]>last[p][0]: last[p]=(r["hlc"],r.get("operation"),r.get("sha256"))
own=[float(v[0][:13])/1000 for v in last.values() if v[0].endswith("-g1-m21")]
print("newest own put",time.strftime("%H:%M:%S",time.localtime(max(own))),"own puts last hour",sum(t>time.time()-3600 for t in own))
c=collections.Counter();ex=[]
out=subprocess.run(["git","-c","core.quotepath=off","ls-files","-mo","--exclude-standard","-z","--","✏️s","🧰️framework","🌎️hub"],capture_output=True,text=True).stdout.split("\0")
for p in filter(None,out):
    try:s=os.stat(p)
    except OSError:continue
    if s.st_mtime<time.time()-8*3600: continue
    h=hashlib.sha256(open(p,"rb").read()).hexdigest();v=last.get(p)
    k="published" if v and v[2]==h else ("never published" if not v else "newer or older version published")
    c[k]+=1
    if k!="published": ex.append((s.st_mtime,k,p))
print(dict(c))
ex.sort();h=collections.Counter(time.strftime("%H",time.localtime(m))+" "+k for m,k,_ in ex);print(sorted(h.items()))
import sys
if "--touch" in sys.argv:
    noticed=set()
    for line in open(".cache/f/unpublished-edits.jsonl",encoding="utf8"):
        try: row=json.loads(line)
        except ValueError: continue
        if row.get("atMs",0)/1000>time.time()-3600: noticed.add(row.get("path"))
    fresh=edits=0
    for m,k,p in sorted(ex,key=lambda row:(not row[2].endswith("Cargo.toml"),row[0])):
        if m>time.time()-420 or p in noticed: continue
        if k=="never published":
            if fresh>=48: continue
            fresh+=1
        else: edits+=1
        os.utime(p)
    n=(fresh,"new",edits,"edited")
    print("touched",n)
if "--list" in sys.argv:
    for m,k,p in ex: print(k.split()[0],time.strftime("%H:%M",time.localtime(m)),p)
for m,k,p in ex[:1]+ex[-1:]: print(time.strftime("%H:%M",time.localtime(m)),k,p[-110:])
