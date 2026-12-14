import json,os,time,hashlib,collections
R="/Users/ueli/Documents/semio";B="/Users/Shared/semio-store/v1/blobs"
res=[r for r in json.load(open("bow-tools/full.json")) if r["kind"]!="echo" and r["prevop"] is not None]
log=[];c=collections.Counter()
def add(p,a,k):
    c[a.split(" ")[0]]+=1; log.append((p,k,a,time.strftime("%H:%M:%S")))
for r in res:
    p=r["path"];f=os.path.join(R,p);k=r["kind"]
    if r["laterevents"]>0: add(p,"SKIP later-event-by-peer",k);continue
    cur=hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.isfile(f) else None
    if cur!=r["sha"]: add(p,"SKIP file differs from m13 put (already restored or edited)" if cur else "SKIP file absent",k);continue
    if os.stat(f).st_mtime>r["ms"]/1000+120: add(p,"SKIP mtime after m13 put",k);continue
    if r["prevop"]=="delete":
        os.remove(f);d=os.path.dirname(f)
        while d!=R:
            try:os.rmdir(d)
            except OSError:break
            d=os.path.dirname(d)
        add(p,"deleted (head was delete)",k);continue
    s=r["prevsha"];bf=f"{B}/{s[:2]}/{s}"
    if not os.path.isfile(bf): add(p,"SKIP blob missing",k);continue
    data=open(bf,"rb").read()
    if hashlib.sha256(data).hexdigest()!=s: add(p,"SKIP blob corrupt",k);continue
    st=os.stat(f);tmp=f+".bow.tmp";open(tmp,"wb").write(data);os.chmod(tmp,st.st_mode&0o7777);os.replace(tmp,f)
    add(p,"restored "+s[:8],k)
json.dump(log,open("bow-tools/bow-log.json","w"),ensure_ascii=False)
print(c)
