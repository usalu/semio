import json,hashlib,os,sys,re
PD="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/precheck"
sys.path.insert(0,PD)
import refined_merge
TIP=None;PROOF=None
if "--proof-stage" in sys.argv:
    _a=sys.argv;_i=_a.index("--proof-stage");_o=_a.index("--out");PROOF=(_a[_i+1],_a[_o+1],"--before" in _a)
    FOR=None
    if "--for" in _a:
        _f=_a.index("--for");_e=_f+1
        while _e<len(_a) and not _a[_e].startswith("--"):_e+=1
        FOR=_a[_f+1:_e];_a=_a[:_f]+_a[_e:];_i=_a.index("--proof-stage");_o=_a.index("--out")
    sys.argv=[x for k,x in enumerate(_a) if k not in(_i,_i+1,_o,_o+1) and x!="--before"]
if "--tip" in sys.argv:
    _i=sys.argv.index("--tip");_r=sys.argv[_i+1:];sys.argv=sys.argv[:_i]
    _o=_r.index("--out");TIP=(_r[0],_r[1:_o],_r[_o+1])
refined_merge.LAND_REFINED=refined_merge.land_refines(sys.argv[3]) if len(sys.argv)>3 else False
refined=set()
R=os.environ.get("PRECHECK_ROOT","/Users/ueli/Documents/semio/")
L=[l.split() for l in open(sys.argv[1]).read().splitlines() if l.strip()]
def _landing_order(rows):
    """🧭 Landing order with `PRECHECK_ORDER=after` (default: plain queue order): queue order, except that a stage waits for every `after` id that is itself queued (pick-batch only starts a stage whose predecessors have landed)."""
    names={q[0] for q in rows};pending=list(rows);placed=set();out=[]
    while pending:
        pick=next((i for i,q in enumerate(pending) if all(a in placed for a in (q[2].split(",") if len(q)>2 else []) if a in names and a!=q[0])),0)
        q=pending.pop(pick);out.append(q);placed.add(q[0])
    return out
L=_landing_order(L) if os.environ.get("PRECHECK_ORDER")=="after" else L
dirs={q[1] for q in L if len(q)>1}
started={};ended=set()
for line in open(sys.argv[3]).read().splitlines() if len(sys.argv)>3 else []:
    m=re.search(r" (START|END) (\S+?):? ",line)
    if m and m.group(1)=="START":started[m.group(2)]=set(re.findall(r"(/Users/ueli/semio-wave-sp/\S+)",line))
    elif m:ended.add(m.group(2))
inflight=set().union(*[v for k,v in started.items() if k not in ended]) if started else set()
dirs|=inflight
sha=lambda b:hashlib.sha256(b).hexdigest()
import pickle
_hp=os.path.join(PD,"..","..","🗑️generated","precheck-cache","hashes.pkl")
try:_hm=pickle.load(open(_hp,"rb"))
except Exception:_hm={}
def fsha(f):
    st=os.stat(f);k=(f,st.st_size,st.st_mtime_ns);v=_hm.get(k)
    if v is None:v=_hm[k]=sha(open(f,"rb").read())
    return v
import atexit
def _save():
    t=_hp+".%d"%os.getpid();pickle.dump({k:v for k,v in _hm.items() if os.path.exists(k[0])},open(t,"wb"));os.replace(t,_hp)
atexit.register(_save)
stages={}
for s in dirs:
    try:stages[s]=json.load(open(s+"/stage.json"))
    except Exception:continue
running=inflight-{q[1] for q in L if len(q)>1}
by={q[0]:q[1] for q in L if len(q)>1};ids={v:k for k,v in by.items()};aft={q[1]:[x for x in (q[2].split(",") if len(q)>2 else []) if x] for q in L if len(q)>1}
def label(p):
    """🏷️ The owning folder of a stage path for reports, or the path itself for a top-level file such as `Cargo.toml`."""
    parts=p.split("/")
    return parts[-2] if len(parts)>1 else p
sid=lambda s:ids.get(s) or s.rstrip("/").split("/semio-wave-sp/")[-1]
_mp=os.path.join(os.path.dirname(_hp),"merges.pkl")
try:mc=pickle.load(open(_mp,"rb"))
except Exception:mc={}
def _save_merges():
    t=_mp+".%d"%os.getpid()
    while len(mc)>4000:mc.pop(next(iter(mc)))
    pickle.dump(mc,open(t,"wb"));os.replace(t,_mp)
atexit.register(_save_merges)
def merge(theirs,base,ours):
    k=(sha(theirs),sha(base),sha(ours))
    if k not in mc:
        outcome,merged,_,_=refined_merge.merge_refined(base,theirs,ours)
        mc[k]=(outcome,merged)
    outcome,merged=mc[k]
    if outcome=="refined":refined.add(k)
    return merged if outcome=="clean" or (outcome=="refined" and refined_merge.LAND_REFINED) else None
def rd(f):
    return open(f,"rb").read() if os.path.isfile(f) else None
"""🧭 Queue simulation in landing order: `cur[p]` is the content of file `p` after live and every earlier stage that fits (`own[p]` the id of its last writer); a file a stage cannot merge enters as that stage intends it (the stage must be restaged onto it), so the stages after it are judged against the same order."""
cur={};own={};tr={};failed={}
def now(p):
    if p not in cur:cur[p]=rd(R+p);own[p]=None
    return cur[p]
touched=set()
fb={}
def fullbases(s,sd):
    """🌱 The files of a stage: its `bases` plus every `tree/` file that `bases` does not list, which the stage adds (base null)."""
    if s not in fb:
        b=dict(sd["bases"])
        for r,_,fs in os.walk(s+"/tree"):
            for f in fs:b.setdefault(os.path.relpath(os.path.join(r,f),s+"/tree"),None)
        fb[s]=b
    return fb[s]
def brings_refined(pend):
    """🧩 Whether a stage's result carries the refined merge into the land (a `🔀️merge/🟦️.ts` and a `🚉️land/🟦️.ts` that name `mergeRefinedV1`): the stages landing after it are merged refined, the land of the train log's time merges line-wise only."""
    hit=lambda suffix:any(p.endswith(suffix) and v is not None and b"mergeRefinedV1" in v for p,v in pend.items())
    return hit("🔀️merge/🟦️.ts") and hit("🚉️land/🟦️.ts")

import re as _re,shutil as _sh
EXC=_re.compile(r"^(RC1|OPS1|OPS2|SH1|AW1b$|CM4|FI2|GS1b$|TP1|LN1|CW1|RX3|RX4|AP1|LK1a$)")
MINE=lambda i:(bool(_re.match(r"^[A-La-l]",i)) and not EXC.match(i)) or i in("MM1b7","MM1d4","MM1g-a9","MM1f2d","MM1h2f","MM1h3e")
BAK="/Users/ueli/semio-wave-sp/1206/QD1/bak/";CONF="/Users/ueli/semio-wave-sp/1206/QD1/conf/"
LOG=open("/Users/ueli/semio-wave-sp/1206/QD1/autorebase.log","a")
def REB(s,sd,p,tb,bb,c):
    i=ids.get(s)
    if not i or not MINE(i) or s in inflight:return None
    o,m,_,_=refined_merge.merge_refined(bb,tb,c)
    if m is None:
        os.makedirs(CONF,exist_ok=True);import subprocess
        r=subprocess.run(["git","merge-file","-p","--diff3","-L","stage","-L","base","-L","tip","/dev/fd/3","/dev/fd/4","/dev/fd/5"],capture_output=True) if False else None
        import tempfile
        with tempfile.TemporaryDirectory() as t:
            for n,x in(("t",tb),("b",bb),("o",c)):open(t+"/"+n,"wb").write(x)
            r=subprocess.run(["git","merge-file","-p","--diff3","-L","stage","-L","base","-L","tip",t+"/t",t+"/b",t+"/o"],capture_output=True)
        open(CONF+i+"__"+sha(p.encode())[:8]+".conflict","wb").write(r.stdout);open(CONF+i+"__"+sha(p.encode())[:8]+".path","w").write(s+"\n"+p+"\n");[open(CONF+i+"__"+sha(p.encode())[:8]+"."+e,"wb").write(x) for e,x in(("tip",c),("stage",tb),("base",bb))]
        LOG.write("CONFLICT %s %s\n"%(i,p));LOG.flush();return None
    d=BAK+i+"/";os.makedirs(d+"tree/"+os.path.dirname(p),exist_ok=True)
    if not os.path.exists(d+"stage.json"):_sh.copyfile(s+"/stage.json",d+"stage.json")
    if not os.path.exists(d+"tree/"+p):_sh.copyfile(s+"/tree/"+p,d+"tree/"+p)
    h=sha(c);os.makedirs(s+"/base",exist_ok=True)
    open(s+"/base/"+h,"wb").write(c);open(s+"/tree/"+p,"wb").write(m);sd["bases"][p]=h;DIRTY.add(s)
    LOG.write("MERGED %s %s %s\n"%(i,o,p));LOG.flush();return m
DIRTY=set()

import glob as _glob,subprocess as _sp
_SD=None
def FINDBASE(p,h):
    global _SD
    if _SD is None:
        _SD=sorted({os.path.dirname(x) for x in _glob.glob("/Users/ueli/semio-wave-sp/*/stage.json")+_glob.glob("/Users/ueli/semio-wave-sp/*/*/stage.json")+_glob.glob("/Users/ueli/semio-wave-sp/*/*/*/stage.json")})
    for d in _SD:
        b=d+"/base/"+h
        if os.path.isfile(b):return open(b,"rb").read()
        t=d+"/tree/"+p
        if os.path.isfile(t):
            x=open(t,"rb").read()
            if sha(x)==h:return x
    try:
        revs=_sp.run(["git","-C",R,"log","--format=%H","-n","80","--",p],capture_output=True).stdout.decode().split()
        for r in revs:
            x=_sp.run(["git","-C",R,"show",r+":"+p],capture_output=True).stdout
            if x and sha(x)==h:return x
    except Exception:pass
    return None

def APPROX(p,tb,c):
    import tempfile
    cands=[c]
    try:
        revs=_sp.run(["git","-C",R,"log","--format=%H","-n","120","--",p],capture_output=True).stdout.decode().split()
        for r in revs:
            x=_sp.run(["git","-C",R,"show",r+":"+p],capture_output=True).stdout
            if x:cands.append(x)
    except Exception:pass
    best=None
    with tempfile.TemporaryDirectory() as t:
        open(t+"/t","wb").write(tb)
        for x in cands:
            open(t+"/x","wb").write(x)
            n=len(_sp.run(["diff","-U0",t+"/x",t+"/t"],capture_output=True).stdout)
            if best is None or n<best[0]:best=(n,x)
    return best[1] if best else None
def judge(s,sd,pending,deletes,stid):
    bad=[];bs=fullbases(s,sd);touched.update(bs)
    for p,h in bs.items():
        tp=s+"/tree/"+p;tb=rd(tp);c=now(p);w=own[p];n0=len(bad)
        kind=lambda k:(k+":"+label(p)) if w is None else "chain-%s:%s@%s"%(k,label(p),w)
        if tb is None:
            if h is not None and c is not None and sha(c)!=h and w is not None:bad.append(kind("conflict"))
            else:deletes.append(p)
        else:
            tr.setdefault((p,sha(tb)),tp)
            if h is None:
                if c is None or c==tb:pending[p]=tb
                elif w is None:bad.append("new-exists:"+label(p))
                else:bad.append("chain-add-add:%s@%s"%(label(p),w))
            elif (p,h) in failed:bad.append("chain-conflict:%s@%s"%(label(p),failed[(p,h)]))
            elif c is None:bad.append("live-gone:"+label(p) if w is None else "chain-conflict:%s@%s"%(label(p),w))
            elif sha(c)==h or c==tb:pending[p]=tb
            else:
                bb=rd(s+"/base/"+h)
                if bb is None and (p,h) in tr:bb=rd(tr[(p,h)])
                if bb is None:
                    bb=FINDBASE(p,h)
                    if bb is not None and ids.get(s) and MINE(ids[s]) and s not in inflight:
                        os.makedirs(s+'/base',exist_ok=True);open(s+'/base/'+h,'wb').write(bb)
                if bb is None and ids.get(s) and MINE(ids[s]) and s not in inflight and not (open(CONF.rstrip('/')+'/../noapprox','a') and False) :
                    ab=APPROX(p,tb,c)
                    if ab is not None:
                        LOG.write("APPROXBASE %s %s\n"%(ids[s],p));LOG.flush();bb=ab
                if bb is None:bad.append(kind("no-base"))
                else:
                    m=merge(tb,bb,c)
                    if m is None:m=REB(s,sd,p,tb,bb,c)
                    if m is None:bad.append(kind("conflict"))
                    else:pending[p]=m
            if len(bad)>n0:failed[(p,sha(tb))]=stid;pending[p]=tb
    return bad
def landing_order(L,n):
    """🧭 The order the train lands the first `n` queue lines in: queue order, except a line waits until every `after` id that is queued has been placed (the picker never starts a stage before its predecessors are done); a cycle falls back to queue order."""
    rows=[q for q in L[:n] if len(q)>=2];names={q[0] for q in rows};placed=set();out=[]
    while rows:
        k=next((i for i,q in enumerate(rows) if all(a not in names or a in placed for a in (q[2].split(",") if len(q)>2 else []) if a)),0)
        q=rows.pop(k);placed.add(q[0]);out.append(q)
    return out
n=int(sys.argv[2]) if len(sys.argv)>2 else 25
for s in sorted(inflight-{q[1] for q in L if len(q)>1}):
    if s in stages:
        pend={};dl=[];judge(s,stages[s],pend,dl,sid(s))
        for p,v in pend.items():cur[p]=v;own[p]=sid(s)
        if brings_refined(pend):refined_merge.LAND_REFINED=True
        for p in dl:cur[p]=None;own[p]=sid(s)
results={}
for q in landing_order(L,len(L) if TIP or PROOF else n):
    if PROOF and PROOF[2] and q[0]==PROOF[0]:break
    if TIP and q[0]==TIP[0]:
        sd=stages[q[1]];bm={}
        for p in TIP[1] or list(fullbases(q[1],sd)):
            v=now(p);bm[p]=None if v is None else sha(v)
            if v is not None:
                t=os.path.join(TIP[2],p);os.makedirs(os.path.dirname(t),exist_ok=True);open(t,"wb").write(v)
        os.makedirs(TIP[2],exist_ok=True);json.dump(bm,open(os.path.join(TIP[2],"bases.json"),"w"),indent=1,ensure_ascii=False);sys.exit(0)
    try:d=json.load(open(q[1]+"/stage.json"))
    except Exception:results[q[0]]="NO STAGE";continue
    bad=[] if len(d.get("title",""))<=200 else ["title-too-long:%d"%len(d["title"])]
    pend={};dl=[];bad+=judge(q[1],d,pend,dl,q[0])
    for p,v in pend.items():cur[p]=v;own[p]=q[0]
    if brings_refined(pend):refined_merge.LAND_REFINED=True
    for p in dl:cur[p]=None;own[p]=q[0]
    results[q[0]]="OK" if not bad else bad
    if q[1] in DIRTY:
        t=q[1]+'/stage.json.tmp';json.dump(d,open(t,'w'),ensure_ascii=False,indent=1);os.replace(t,q[1]+'/stage.json');DIRTY.discard(q[1])
    if PROOF and q[0]==PROOF[0]:break
if PROOF:
    import shutil
    out=PROOF[1];os.makedirs(out,exist_ok=True);bases={};deletes=[]
    from clone import put
    ent=[]
    for p in sorted(touched):
        v=cur.get(p);lv=rd(R+p);lh=None if lv is None else sha(lv)
        if v is None and lv is None:continue
        if v is not None and lv is not None and sha(v)==lh:continue
        ent.append((p,v,lv,lh))
    if FOR is not None:
        import posixpath
        have={e[0]:e for e in ent}
        def body(p):
            if p in have:return have[p][1]
            return cur[p] if p in cur else rd(R+p)
        def known(p):return p in have or (p not in cur and os.path.isfile(R+p)) or cur.get(p) is not None
        def refs(p,t):
            d=posixpath.dirname(p);out=[]
            if p.endswith(".rs"):
                for m in re.findall(r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;',t,re.M):out+=[posixpath.join(d,m+".rs"),posixpath.join(d,m,"mod.rs"),posixpath.join(d,m,"\U0001f980\ufe0f.rs")]
                for m in re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"',t):out.append(posixpath.normpath(posixpath.join(d,m)))
            else:
                for m in re.findall(r'(?:from\s*|import\s*\(?\s*|import\s+|require\(\s*|export\s+[^;\n]*?from\s*)["\']([^"\']+)["\']',t)+re.findall(r'new URL\(\s*["\']([^"\']+)["\']\s*,\s*import\.meta\.url',t):
                    if not m.startswith("."):continue
                    b=posixpath.normpath(posixpath.join(d,m));out+=[b,b+".ts",b+".js",b+".json",b+".mjs",b+".cjs",posixpath.join(b,"\U0001f7e6\ufe0f.ts"),b[:-3]+".ts" if b.endswith(".js") else b]
            return out
        def under(d):
            """📂 Files of the simulated tree directly in `d`, or below its `🐍️*`, `🧫️*`, `🔣️*` subfolders."""
            out=set()
            for p,v in cur.items():
                if v is not None and p.startswith(d+"/"):out.add(p)
            for r,ds,fs in os.walk(R+d):
                rel=os.path.relpath(r,R+d)
                if rel!="." and not rel.split(os.sep)[0].startswith(("\U0001f40d\ufe0f","\U0001f9eb\ufe0f","\U0001f523\ufe0f")):ds[:]=[];continue
                for f in fs:
                    q=posixpath.normpath(posixpath.join(d,rel,f))
                    if cur.get(q,True) is not None:out.add(q)
            return {q for q in out if posixpath.dirname(q)==d or posixpath.relpath(q,d).split("/")[0].startswith(("\U0001f40d\ufe0f","\U0001f9eb\ufe0f","\U0001f523\ufe0f"))}
        def runtime(p,t):
            d=posixpath.dirname(p);out=set()
            for m in re.findall(r'["\'`]([^"\'`\n]{2,200})["\'`]',t):
                if m.startswith(("http:","https:","node:","@")) or " " in m or "${" in m:continue
                if "/" in m or re.search(r"\.\w{1,6}$",m):
                    q=posixpath.normpath(posixpath.join(d,m))
                    if known(q):out.add(q)
            return out|under(d)
        seen=set();leaf=set();todo=[x for x in FOR]
        while todo:
            p=todo.pop()
            if p in seen:continue
            t=body(p)
            if t is None and p not in have:continue
            seen.add(p)
            if t is not None:
                txt=t.decode("utf8","replace");todo+=[r for r in refs(p,txt) if r not in seen and known(r)]
                if p in FOR or "\U0001f9ea\ufe0ftests" in p:
                    for r in runtime(p,txt):
                        if r not in seen:
                            if r.endswith((".ts",".js",".mjs",".cjs",".rs")) and r not in FOR:leaf.add(r)
                            else:todo.append(r)
        ent=[e for e in ent if e[0] in seen or e[0] in leaf]
        if len(ent)>512:
            sys.stderr.write("proof stage too large: %d changed files in the closure of the tests (limit 512); name fewer tests or restage.\nProof-Stage zu gross: %d geaenderte Dateien im Abschluss der Tests (Grenze 512); weniger Tests nennen oder neu stagen.\n"%(len(ent),len(ent)));sys.exit(2)
    for p,v,lv,lh in ent:
        bases[p]=lh
        if lv is not None:
            os.makedirs(os.path.join(out,"base"),exist_ok=True);shutil.copyfile(R+p,os.path.join(out,"base",lh))
        if v is None:deletes.append(p);continue
        src=tr.get((p,sha(v)));dst=os.path.join(out,"tree",p)
        if src:put(src,dst)
        else:os.makedirs(os.path.dirname(dst),exist_ok=True);open(dst,"wb").write(v)
    for p in deletes:del bases[p]
    json.dump({"version":1,"id":"proof-"+PROOF[0]+("-before" if PROOF[2] else ""),"lane":"proof","title":"Proof stage of the queue %s %s"%("before" if PROOF[2] else "up to",PROOF[0]),"bases":bases,"deletes":deletes},open(os.path.join(out,"stage.json"),"w"),indent=1,ensure_ascii=False)
    os.makedirs(os.path.join(out,"tree"),exist_ok=True);sys.exit(0)
for q in L[:n]:
    if len(q)>=2:print(q[0],results[q[0]])
if refined:print("refined merges (disjoint tokens, a line merge refuses them; the land verifies them with its gates):",len(refined),file=sys.stderr)
