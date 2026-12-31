"""🗺️ One list by path of the unsent files saved from all machines, for stage-reach.py: who else has changed a file a landing edits. Built only from the hub's copies (<m>-unsent.sqlite, <m>-lost.sqlite table `late`), the journals and live; asks no machine. A text counts as unsent while live does not hold it and no journal ever carried it for its path. `copied` says how old a machine's copy is: work written there later is not in it.
Writes ~/.local/share/semio/unsent-by-path.json: {"version":1,"madeAt":ms,"copied":{"g1-m02":ms},"paths":{"<path>":[{"machine","sha256","bytes","mtimeMs"}]}}
Usage: python3 -I unsent-by-path.py"""
import collections,glob,hashlib,json,os,re,sqlite3,time
R="/Users/ueli/Documents/semio/";L=os.path.expanduser("~/.local/share/semio/");os.chdir(R);W=collections.defaultdict(dict);copied={}
for f in sorted(glob.glob(L+"m[0-9][0-9]-unsent.sqlite")):
    m="g1-"+os.path.basename(f)[:3];copied[m]=int(os.path.getmtime(f)*1000);d=sqlite3.connect(f"file:{f}?mode=ro",uri=True,timeout=60)
    try:
        for p,s,b,t in d.execute("select path,sha256,bytes,mtime_ms from files where sha256 is not null and sha256!=ifnull(live_sha256,'')"):W[p][m,s]=(b,t)
    except sqlite3.Error as e:print(m,"not read:",e)
    g=f.replace("-unsent","-lost")
    if os.path.isfile(g) and os.path.getsize(g):
        try:
            for p,s,b,t in sqlite3.connect(f"file:{g}?mode=ro",uri=True,timeout=60).execute("select path,sha256,bytes,mtime_ms from late"):
                for k in [k for k in W[p] if k[0]==m]:del W[p][k]
                W[p][m,s]=(b,t)
        except sqlite3.Error:pass
total=sum(map(len,W.values()));known=collections.defaultdict(set)
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"')
        if i<0:continue
        p=l[i+8:l.find('"',i+8)]
        if p in W:
            j=l.find('"sha256":"')
            if j>=0:known[p].add(l[j+10:j+74])
out={}
for p,v in W.items():
    if re.search(r"(^|/)(\.git|\.cache|⚡️cache|node_modules)/",p):continue
    live=hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
    rows=[{"machine":m,"sha256":s,"bytes":b,"mtimeMs":int(t or 0)} for (m,s),(b,t) in sorted(v.items()) if s!=live and s not in known[p]]
    if rows:out[p]=rows
o=L+"unsent-by-path.json";json.dump({"version":1,"madeAt":int(time.time()*1000),"copied":copied,"paths":out},open(o+".new","w",encoding="utf8"),ensure_ascii=False);os.rename(o+".new",o)
C=collections.Counter(r["machine"] for v in out.values() for r in v);E=collections.Counter(r["machine"] for p,v in out.items() if os.path.isfile(p) for r in v)
print(time.strftime("%T"),total,"saved texts,",len(out),"paths still unsent,",sum(os.path.isfile(p) for p in out),"of them exist on live with another text")
for m in sorted(copied):print(m,C[m],"unsent,",E[m],"edits of live files, copy of",time.strftime("%d %H:%M",time.localtime(copied[m]/1000)))
