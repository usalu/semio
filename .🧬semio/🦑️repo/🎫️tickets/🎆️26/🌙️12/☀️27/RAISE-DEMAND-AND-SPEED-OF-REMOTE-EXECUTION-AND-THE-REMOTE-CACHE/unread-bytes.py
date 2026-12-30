"""Read only: whose results in the live index nobody has read, in bytes, by origin, profile, crate type, crate and size."""
import collections,json,os,time
os.chdir("/Users/ueli/Documents/semio")
S=os.path.expanduser("~/.cache/semio/cas/v1/o");G=2**30;now=time.time()*1000
rows=[];users=collections.Counter()
with open(".cache/b/p/m/fleet/cache-server/v1/.retention/index.snapshot.jsonl",errors="replace") as h:
    h.readline()
    for l in h:
        try:k,_,read,meta=json.loads(l)[:4]
        except Exception:continue
        rows.append((read,meta));users.update(set(meta.get("refs") or []))
sample=next((m for _,m in rows if (m.get("declaration")or{}).get("kind")=="rust-unit"),None);print(json.dumps(sample)[:900])
size={}
def sz(d):
    if d not in size:
        try:size[d]=os.stat(S+"/"+d[:2]+"/"+d[2:]).st_size
        except OSError:size[d]=0
    return size[d]
T=collections.defaultdict(lambda:collections.defaultdict(lambda:[0,0,0.,0.]));tot=0;start=time.time()
for read,m in rows:
    d=m.get("declaration")or{};st=m.get("storedAt",0)
    if now-st<2*36e5:continue
    s=sum(sz(x)/users[x] for x in set(m.get("refs")or[]));u=read<=st+5000
    f={"kind":d.get("kind","none"),"size":"<1 MB" if s<1e6 else "1-10" if s<1e7 else "10-50" if s<5e7 else ">50 MB","hour":min(48,int((now-st)/36e5)//6*6)}
    if d.get("kind")=="rust-unit":
        for q in("origin","profile","lane","crate","crateType","types","target","emit","configuration","platform"):
            v=d.get(q,m.get(q))
            if v is not None:f[q]=str(v)[:60]
    for q,v in f.items():
        r=T[q][v];r[0]+=1;r[1]+=u;r[2]+=s;r[3]+=s*u
print("seconds",round(time.time()-start),"entries",len(rows))
for q,t in T.items():
    print(q)
    for v,(n,u,b,x) in sorted(t.items(),key=lambda i:-i[1][3])[:12]:print(f"   {v!s:42} {n:6} entries, unread {100*u/n:3.0f} % | {b/G:6.2f} GiB, unread {x/G:6.2f} = {100*x/max(b,1):.0f} %")
