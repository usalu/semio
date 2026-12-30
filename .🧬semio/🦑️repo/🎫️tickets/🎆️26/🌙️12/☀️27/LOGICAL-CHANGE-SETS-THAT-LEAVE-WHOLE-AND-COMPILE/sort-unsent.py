"""🗃️ Sorts what a machine that only receives still holds, against live and all journals as they are now. For every path only the machine's newest text counts. Writes <m>-sorted.json and the texts of new files and clean joins below <m>-sorted/tree; lands nothing, changes nothing on the machine.
States: on-live; fleet-had-it (a published text, no own work); contained (the join is live's text); new-file; clean-join; conflict; no-base (live has the path, no older text is near); removed-since (live lacks it, the fleet had or deleted it); ignored.
Usage: python3 -I sort-unsent.py <m22> [--tickets: ticket folders too] [--only=<pattern of paths>] [--tag=-tools: other names for the result]"""
import collections,glob,hashlib,json,os,re,shutil,sqlite3,subprocess,sys,tempfile,time,zlib
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
m=sys.argv[1];L=os.path.expanduser("~/.local/share/semio/");U=L+"unsealed-2026-12-29/";R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/";sha=lambda b:hashlib.sha256(b).hexdigest();env={**os.environ,"GIT_OPTIONAL_LOCKS":"0","SEMIO_REPO_SELF_REINSTALL":"off"}
read=lambda f:open(f,"rb").read() if os.path.isfile(f) else None;blob=lambda s:read(f"{S}blobs/{s[:2]}/{s}")
d=sqlite3.connect("file:"+L+m+"-unsent.sqlite?mode=ro",uri=True);latest={}
for p,s,t in d.execute("select path,sha256,mtime_ms from files"):latest[p]=(t,s,None)
for r in json.load(open(U+m+".judged.json")):
    if r.get("sha256") and (r["path"] not in latest or r["mtimeMs"]>latest[r["path"]][0]+1500):latest[r["path"]]=(r["mtimeMs"],r["sha256"],r.get("text"))
if "--tickets" not in sys.argv:latest={p:v for p,v in latest.items() if "🎫️tickets/" not in p}
latest={p:v for p,v in latest.items() if "⚡️cache" not in p}
ONLY=next((a[7:] for a in sys.argv if a.startswith("--only=")),None);tag=next((a[6:] for a in sys.argv if a.startswith("--tag=")),"")
if ONLY:latest={p:v for p,v in latest.items() if re.search(ONLY,p)}
def text(s,named):
    row=d.execute("select z from texts where sha256=?",(s,)).fetchone()
    if row:return zlib.decompress(row[0])
    for f in filter(None,(named,U+"texts/"+s)):
        b=read(f)
        if b is not None and sha(b)==s:return b
    return blob(s)
journal=collections.defaultdict(list)
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    o=f.split("/")[-3]
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in latest:
            e=json.loads(l);journal[p].append((int(e["hlc"][:13]),o,e["operation"],e.get("sha256")or""))
names=sorted(latest);out=subprocess.run(["git","-c","core.fsmonitor=false","cat-file","--batch"],cwd=R,input="".join(f"HEAD:{p}\n" for p in names).encode(),capture_output=True,env=env).stdout;head={};at=0
for p in names:
    e=out.index(b"\n",at);line=out[at:e];at=e+1
    if line.endswith(b" missing"):continue
    n=int(line.split(b" ")[-1]);head[p]=out[at:at+n];at+=n+1
lines=lambda b:collections.Counter(b.decode("utf8","replace").split("\n"));T=tempfile.mkdtemp()+"/";W=L+m+tag+"-sorted/";shutil.rmtree(W,ignore_errors=True);rows=[]
def join(live,base,mine):
    for n,b in(("l",live),("o",base),("t",mine)):open(T+n,"wb").write(b)
    r=subprocess.run(["git","merge-file","-p",T+"l",T+"o",T+"t"],capture_output=True);return r.returncode,r.stdout
for p in names:
    t,s,named=latest[p];b=text(s,named);live=read(R+p);h=sorted(journal[p]);known={x[3] for x in h};row={"path":p,"sha256":s,"time":int(t),"live":sha(live) if live is not None else None}
    if b is None:row["state"]="text-missing"
    elif live==b:row["state"]="on-live"
    elif s in known or head.get(p)==b:row["state"]="fleet-had-it"
    elif live is None:
        row["state"]="removed-since" if h or p in head else "new-file";row["last"]=h[-1][1:3] if h else None
    elif b"\0" in b[:8000]:row["state"]="conflict";row["why"]="binary"
    else:
        older=[(x[0],x[3]) for x in h if x[2]=="put" and x[3] and x[0]<=t];options={}
        for when,k in older[-40:]:
            c=blob(k)
            if c is not None:options[k]=(when,c)
        if p in head:options["head"]=(0,head[p])
        if not options:row["state"]="no-base"
        else:
            mine=lines(b);far={}
            def near(c,far=far,mine=mine):
                k=id(c)
                if k not in far:x=lines(c);far[k]=sum(((x-mine)+(mine-x)).values())
                return far[k]
            k=min(options,key=lambda k:(near(options[k][1]),-options[k][0]));base=options[k][1];row["base"]=k[:12];row["distance"]=near(base);row["size"]=sum(mine.values())
            if row["distance"]>row["size"]:row["state"]="no-base"
            else:
                code,joined=join(live,base,b)
                if code:row["state"]="conflict";row["conflicts"]=code
                elif joined==live:row["state"]="contained"
                else:
                    row["state"]="clean-join";gone=lines(live)-lines(joined)-(lines(base)-mine);row["lines-of-others-gone"]=sum(gone.values());row["newer-by"]=sorted({x[1] for x in h if x[0]>t})
                    q=W+"tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(joined)
    if row["state"]=="new-file":q=W+"tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(b)
    rows.append(row)
json.dump(rows,open(L+m+tag+"-sorted.json","w"),ensure_ascii=False,indent=0);C=collections.Counter(r["state"] for r in rows);print(time.strftime("%T"),m,len(rows),dict(C))
area=lambda p:"/".join(p.split("/")[:3]) if p.startswith("✏️s") else "/".join(p.split("/")[:5]) if "🛍️products/" in p else "/".join(p.split("/")[:3])
A=collections.defaultdict(collections.Counter)
for r in rows:
    if r["state"] not in("on-live","fleet-had-it","contained"):A[area(r["path"])][r["state"]]+=1
for a,c in sorted(A.items(),key=lambda x:-sum(x[1].values()))[:30]:print("  ",dict(c),a)
