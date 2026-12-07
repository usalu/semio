import json,hashlib,os,sys,re
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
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
_hp=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","..","🗑️generated","precheck-cache","hashes.pkl")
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
                if bb is None:bad.append(kind("no-base"))
                else:
                    m=merge(tb,bb,c)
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
    if PROOF and q[0]==PROOF[0]:break
if PROOF:
    import shutil
    out=PROOF[1];os.makedirs(out,exist_ok=True);bases={};deletes=[]
    def put(src,dst):
        os.makedirs(os.path.dirname(dst),exist_ok=True)
        if os.path.exists(dst):os.remove(dst)
        try:os.link(src,dst)
        except OSError:shutil.copyfile(src,dst)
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
