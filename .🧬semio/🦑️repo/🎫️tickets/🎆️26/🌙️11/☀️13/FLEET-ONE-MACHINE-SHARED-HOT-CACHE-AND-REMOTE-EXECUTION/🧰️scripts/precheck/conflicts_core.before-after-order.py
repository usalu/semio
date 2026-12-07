import json,hashlib,os,sys,re
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import refined_merge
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
    return open(f,"rb").read() if os.path.exists(f) else None
"""🧭 Queue simulation in landing order: `cur[p]` is the content of file `p` after live and every earlier stage that fits (`own[p]` the id of its last writer); a file a stage cannot merge enters as that stage intends it (the stage must be restaged onto it), so the stages after it are judged against the same order."""
cur={};own={};tr={};failed={}
def now(p):
    if p not in cur:cur[p]=rd(R+p);own[p]=None
    return cur[p]
def judge(s,sd,pending,deletes,stid):
    bad=[]
    for p,h in sd["bases"].items():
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
n=int(sys.argv[2]) if len(sys.argv)>2 else 25
for s in sorted(inflight-{q[1] for q in L if len(q)>1}):
    if s in stages:
        pend={};dl=[];judge(s,stages[s],pend,dl,sid(s))
        for p,v in pend.items():cur[p]=v;own[p]=sid(s)
        for p in dl:cur[p]=None;own[p]=sid(s)
for q in L[:n]:
    if len(q)<2:continue
    try:d=json.load(open(q[1]+"/stage.json"))
    except Exception:print(q[0],"NO STAGE");continue
    bad=[] if len(d.get("title",""))<=200 else ["title-too-long:%d"%len(d["title"])]
    pend={};dl=[];bad+=judge(q[1],d,pend,dl,q[0])
    for p,v in pend.items():cur[p]=v;own[p]=q[0]
    for p in dl:cur[p]=None;own[p]=q[0]
    print(q[0],"OK" if not bad else bad)
if refined:print("refined merges (disjoint tokens, a line merge refuses them; the land verifies them with its gates):",len(refined),file=sys.stderr)
