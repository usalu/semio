import os,sys,json,time,subprocess,collections,glob
R=os.path.expanduser("~/.cache/semio/cas/v1")
lo=float(sys.argv[1]) if len(sys.argv)>1 else 10
hi=float(sys.argv[2]) if len(sys.argv)>2 else 90
now=time.time()
pinned=set()
for f in glob.glob(R+"/p/*.json"):
    try:pinned.update(json.load(open(f)).get("digests",[]))
    except Exception:pass
held=set()
for d in glob.glob(R+"/k/*/??/*"):
    held.add(os.path.basename(os.path.dirname(d))+os.path.basename(d))
rows=[]
for sh in os.listdir(R+"/o"):
    for n in os.listdir(f"{R}/o/{sh}"):
        p=f"{R}/o/{sh}/{n}"
        try:st=os.lstat(p)
        except OSError:continue
        age=(now-st.st_mtime)/60
        if lo<=age<=hi:rows.append((sh+n,st.st_size))
print("objects",len(rows),"bytes",sum(s for _,s in rows))
cls=lambda h:"pinned" if h in pinned else "held" if h in held else "unref"
tot=collections.Counter();by=collections.defaultdict(collections.Counter)
cache={}
def writers(h):
    d=f"{R}/l/{h[:2]}"
    out=set()
    for f in os.listdir(d) if os.path.isdir(d) else []:
        if f=="base.jsonl":continue
        k=d+"/"+f
        if k not in cache:
            try:cache[k]=open(k).read()
            except Exception:cache[k]=""
        if h in cache[k]:out.add(f[:-6])
    return out
pidcmd={}
def cmd(w):
    pid=w.split("-")[0]
    if pid not in pidcmd:
        try:pidcmd[pid]=subprocess.run(["ps","-o","command=","-p",pid],capture_output=True,text=True).stdout.strip()[:110] or "dead"
        except Exception:pidcmd[pid]="?"
    return pidcmd[pid]
for h,s in rows:
    c=cls(h);ws=writers(h);label=cmd(sorted(ws)[0]) if ws else "no-ledger"
    tot[c]+=s;by[label][c]+=s;by[label]["n"]+=1
print({k:round(v/2**30,2) for k,v in tot.items()})
for label,c in sorted(by.items(),key=lambda x:-sum(v for k,v in x[1].items() if k!="n")):
    print(label,{k:(v if k=="n" else round(v/2**20)) for k,v in c.items()})
