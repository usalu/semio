import hashlib,json,os,re,subprocess,sys,time
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","precheck"))
import refined_merge
"""🧺️ Picks the queue lines that may land together: every `after` id has a `DONE|END id rc=0` line, the stage files are disjoint from every running land and from each other; lines in solo.txt go alone and are tried first, so a ready solo line never starves behind ordinary ones. usage: pick-batch.py LOG QUEUE MAX [SOLO]; prints `id stage after` lines."""
def files(stage):
    out=set();t=os.path.join(stage,"tree")
    for r,_,fs in os.walk(t):
        for f in fs:out.add(os.path.relpath(os.path.join(r,f),t))
    try:out|=set(json.load(open(os.path.join(stage,"stage.json"))).get("bases",{}))
    except Exception:pass
    return out
def state(log):
    started={};ended=set();landed=set()
    for l in open(log,errors="replace"):
        m=re.match(r"\S+ START (\S+): repo land (.*)",l)
        if m:started[m.group(1)]=[t for t in m.group(2).split() if t.startswith("/")]
        m=re.match(r"\S+ END (\S+) rc=(\d+)",l)
        if m:
            ended.add(m.group(1))
            if m.group(2)=="0":landed.add(m.group(1))
        m=re.match(r"\S+ DONE (\S+) rc=(\d+)",l)
        if m and m.group(2)=="0":landed.add(m.group(1))
    return [s for i,v in started.items() if i not in ended for s in v],landed
ROOT="/Users/ueli/Documents/semio/"
def sha(path):
    try:return hashlib.sha256(open(path,"rb").read()).hexdigest()
    except OSError:return None
def trees(stages):
    out={}
    for s in stages:
        t=os.path.join(s,"tree")
        for r,_,fs in os.walk(t):
            for f in fs:out.setdefault(sha(os.path.join(r,f)),set()).add((s,os.path.relpath(os.path.join(r,f),t)))
    return out
def ancestors(lines,running):
    """🧬️ Maps each queued stage to the stages that land before it: every running stage plus its transitive `after` ids."""
    by={p[0]:p[1] for p in lines};after={p[1]:[d for d in (p[2].split(",") if len(p)>2 else []) if d] for p in lines};out={}
    for p in lines:
        seen=set(running);todo=list(after[p[1]])
        while todo:
            d=todo.pop()
            if d in by and by[d] not in seen:seen.add(by[d]);todo+=after.get(by[d],[])
        out[p[1]]=seen
    return out
def conflicts(stage,chain,before=frozenset()):
    """🧯️ Names the bases of a stage that cannot rebase onto live (3-way conflict, missing base blob, or a created file that live already holds with other bytes); chain bases (the same path's tree file of a stage that lands before it) are left to the order."""
    try:bases=json.load(open(os.path.join(stage,"stage.json"))).get("bases",{})
    except Exception:return ["stage.json"]
    bad=[]
    for p,h in bases.items():
        live,tree=ROOT+p,os.path.join(stage,"tree",p);lh=sha(live)
        if lh==h or any(o in before and op==p for o,op in chain.get(h,())):continue
        if h is None:
            if lh is not None and os.path.exists(tree) and sha(tree)!=lh:bad.append("new-exists "+p)
            continue
        if lh is None or not os.path.exists(tree):continue
        base=os.path.join(stage,"base",h)
        if not os.path.exists(base):bad.append("no-base "+p);continue
        if refined_merge.merge_files(tree,base,live) is None:bad.append("conflict "+p)
    return bad
def pick(log,queue,maximum,solo=()):
    running,landed=state(log)
    busy=set()
    for s in running:busy|=files(s)
    chosen=[];taken=set()
    lines=[l.split() for l in open(queue) if len(l.split())>=2]
    chain=trees(set(running)|{p[1] for p in lines});before=ancestors(lines,running)
    skipped=[]
    ordered=[l for l in open(queue) if len(l.split())>=2]
    ordered=[l for l in ordered if l.split()[0] in solo]+[l for l in ordered if l.split()[0] not in solo]
    for line in ordered:
        p=line.split()
        if len(p)<2:continue
        i,s=p[0],p[1];a=p[2] if len(p)>2 else ""
        if any(d and d not in landed for d in a.split(",")):continue
        c=files(s)
        if c&busy or c&taken:continue
        bad=conflicts(s,chain,before.get(s,frozenset(running)))
        if bad:skipped.append((i,bad));continue
        if i in solo:
            if not chosen:
                chosen=[(i,s,a)];break
            continue
        chosen.append((i,s,a));taken|=c
        if len(chosen)>=maximum:break
    if skipped:
        with open(os.path.join(os.path.dirname(os.path.abspath(log)),"precheck-skip.txt"),"a") as out:
            for i,bad in skipped:out.write(time.strftime("%H:%M:%S")+" "+i+" "+"; ".join(bad)[:400]+"\n")
    return chosen
if __name__=="__main__":
    log,queue,maximum=sys.argv[1],sys.argv[2],int(sys.argv[3])
    refined_merge.LAND_REFINED=refined_merge.land_refines(log)
    solo=set(open(sys.argv[4]).read().split()) if len(sys.argv)>4 and os.path.exists(sys.argv[4]) else set()
    for i,s,a in pick(log,queue,maximum,solo):print(i,s,a)
