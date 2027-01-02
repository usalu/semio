#!/usr/bin/env python3
"""🔌️ come-back.py <m08>...: what would happen on a Mac whose sync is off when it comes back and all of live arrives, reckoned on the hub without asking the Mac: from worker-readiness's look at all its files (`own-texts-record/g1-<m>.tsv`, rows that say "secured", their texts in `own-texts-secured`), or, where there is none yet, from the older copy of its unsent files (`<m>-unsent.sqlite`). Own texts: in that list, other than live's text now, published by nobody. Says how many, where, how many are secured, which are too large; and whether a start of `repo` is whole when live is there and the own texts STAY (the old sync keeps one that collides), all of them or one at a time. When all are replaced the state is live itself.
LIMIT: what was written there after the copy is not in it; mixtures in the middle of arriving need the Mac's other files and are not reckoned here (door-over-a-mac.py does).
@see door-whole-there.py, own-texts.py"""
import collections,functools,importlib.util,json,os,sqlite3,sys,time,zlib
T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T);S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/")
def tool(n):
    s=importlib.util.spec_from_file_location(n.replace("-","_"),T+"/"+n+".py");m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
def unpack(z):
    for w in(15,-15,31):
        try:return zlib.decompress(z,w)
        except zlib.error:pass
    return None
def main(macs_):
    d,o=tool("door-whole-there"),tool("own-texts");d.imports=functools.lru_cache(None)(d.imports);d.shows=functools.lru_cache(None)(d.shows);live=functools.lru_cache(None)(lambda p:open(L+p,encoding="utf8",errors="replace").read() if os.path.isfile(L+p) else None);out={}
    for m in macs_:
        R=S+"own-texts-record/g1-"+m+".tsv";fresh=os.path.isfile(R);c=sqlite3.connect("file:"+S+m+"-unsent.sqlite?mode=ro&immutable=1",uri=True);rows=list(c.execute("select path,sha256,bytes,mtime_ms from files"));left=list(c.execute("select path,why from left_out"));H=S+"own-texts-secured/g1-"+m+"/";kept=set(os.listdir(H)) if os.path.isdir(H) else set()
        if fresh:
            rows=[(x[0],x[1],int(x[3]) if x[3].isdigit() else 0,0) for x in (l.rstrip("\n").split("\t") for l in open(R,encoding="utf8")) if len(x)>4 and x[4].startswith("secured")];left=[(l.split("\t")[0],"too large") for l in open(R[:-4]+".not-secured.tsv",encoding="utf8") if "arger" in l]
        sent=o.carried({r[1] for r in rows if r[1]});own=[r for r in rows if r[1] and r[1] not in sent and o.sha(L+r[0])!=r[1]];area=collections.Counter("tools" if "🦑️repo/" in r[0] and "🎫️tickets" not in r[0] or "host-capacity" in r[0] else "tickets" if "🎫️tickets" in r[0] else "product" for r in own);secured=sum(r[1] in kept for r in own)
        text={r[0]:r[1] for r in own};zs=lambda h:(lambda q:unpack(q[0]) if q else None)(c.execute("select z from texts where sha256=?",(h,)).fetchone())
        @functools.lru_cache(None)
        def mine(p):
            b=zs(text[p]);b=b if b is not None else open(H+text[p],"rb").read() if text[p] in kept else None;return None if b is None else b.decode("utf8","replace")
        unknown=set()
        def state(on):
            def read(ps):
                r={}
                for p in ps:
                    r[p]=mine(p) if p in on else live(p)
                    if p in on and r[p] is None:unknown.add(p);r[p]=live(p)
                return r
            return d.walk(read)
        seen,today=state(set())[0],set(state(set())[1]);O=set(text);allin=state(O);faults=set(allin[1])-today;inside=sorted(p for p in O if p in allin[0] or p in seen);alone={p:len(set(state({p})[1])-today) for p in inside};bad=sorted(p for p,n in alone.items() if n)
        out[m]={"copyOf":time.strftime("%Y-%m-%d %H:%M",time.localtime(os.path.getmtime(R if fresh else S+m+"-unsent.sqlite"))),"fresh":fresh,"inCopy":len(rows),"own":len(own),"area":dict(area),"secured":secured,"tooLargeOrLeftOut":collections.Counter(w for _,w in left),"ownAtStart":len(inside),"faultsIfAllStay":len(faults),"stopsAlone":bad,"textUnknown":sorted(unknown),"faults":[list(x) for x in sorted(faults)][:40],"ownToolPaths":[p for p in sorted(O) if "🦑️repo/" in p and "🎫️tickets" not in p or "host-capacity" in p]}
        x=out[m];print(m,{k:v for k,v in x.items() if k not in("faults","ownToolPaths","stopsAlone","textUnknown")},"| stops alone",[p[-60:] for p in bad][:6],"| text unknown",len(unknown),flush=True)
    f=S+"fast-landings/come-back.json"
    try:old=json.load(open(f,encoding="utf8"))
    except(OSError,ValueError):old={}
    json.dump({**old,**out},open(f,"w",encoding="utf8"),ensure_ascii=False,indent=1)
if __name__=="__main__":main(sys.argv[1:]) if sys.argv[1:] else print(__doc__)
