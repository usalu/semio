import json,os,collections,time
os.chdir("/Users/ueli/Documents/semio");R=".cache/b/p/m/fleet/cache-server/v1/.retention/";G=2**30
I={}
for l in open(os.path.expanduser("~/.local/share/semio/rce-logs/20261228/index-sizes-2148.tsv")):
    k,s,st,rd,kind=l.rstrip("\n").split("\t");I[k]=(float(s),float(st),float(rd),kind)
D={};first=None;sample=None
for n in("evictions.jsonl.1","evictions.jsonl"):
    try:h=open(R+n,errors="replace")
    except OSError:continue
    for l in h:
        if '"kind":"drop"' not in l:continue
        try:r=json.loads(l)
        except ValueError:continue
        sample=sample or r;first=min(first or r["atMs"],r["atMs"]);D[r.get("key")]=r
print("drop log from",time.strftime("%d %H:%M",time.localtime(first/1000)),"drops",len(D));print(json.dumps(sample)[:400])
hit={k:r for k,r in D.items() if k in I}
print("index entries 21:48:",len(I),"since dropped:",len(hit))
def band(s):return "<1 MB" if s<1e6 else "1-10" if s<1e7 else "10-50" if s<5e7 else ">50 MB"
for name,f in(("kind",lambda k,r:I[k][3]),("size",lambda k,r:band(I[k][0])),("reason",lambda k,r:r.get("reason")),("origin",lambda k,r:r.get("origin"))):
    T=collections.defaultdict(lambda:[0,0,0,0])
    for k,r in hit.items():
        s=I[k][0];a,b=r.get("ageMs"),r.get("lastReadMs")
        u=(b>=a-5000) if a is not None and b is not None else I[k][2]<=I[k][1]+5000
        t=T[f(k,r)];t[0]+=1;t[1]+=u;t[2]+=s;t[3]+=s*u
    print(name)
    for v,(n,u,b,x) in sorted(T.items(),key=lambda i:-i[1][3])[:10]:print(f"  {v!s:20}{n:6} unread {100*u/n:3.0f} % | {b/G:6.2f} GiB unread {x/G:6.2f} = {100*x/max(b,1):.0f} %")
print("=== large or undeclared, unread")
hm=lambda t:time.strftime("%d %H",time.localtime(t/1000))
T=collections.defaultdict(lambda:[0,0]);A=[]
for k,r in hit.items():
    s,st,rd,kind=I[k];a,b=r.get("ageMs"),r.get("lastReadMs")
    if (a is not None and b is not None and b<a-5000):continue
    if kind=="none" and s>1e5 or s>5e7:
        t=T[(kind,">50" if s>5e7 else "<50",r.get("origin"),r.get("reason"),hm(st))];t[0]+=1;t[1]+=s;A.append((r["atMs"]-st)/36e5)
for n,(c,b) in sorted(T.items(),key=lambda i:-i[1][1])[:22]:print(n,c,round(b/G,2),"GiB")
A.sort();print("age at drop h p10 p50 p90",[round(A[int(len(A)*q)],1) for q in(.1,.5,.9)])
