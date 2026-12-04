import json,os,re,sys
"""🧺️ Picks the queue lines that may land together: every `after` id has a `DONE|END id rc=0` line, the stage files are disjoint from every running land and from each other; lines in solo.txt go alone. usage: pick-batch.py LOG QUEUE MAX [SOLO]; prints `id stage after` lines."""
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
def pick(log,queue,maximum,solo=()):
    running,landed=state(log)
    busy=set()
    for s in running:busy|=files(s)
    chosen=[];taken=set()
    for line in open(queue):
        p=line.split()
        if len(p)<2:continue
        i,s=p[0],p[1];a=p[2] if len(p)>2 else ""
        if any(d and d not in landed for d in a.split(",")):continue
        c=files(s)
        if c&busy or c&taken:continue
        if i in solo:
            if not chosen:return [(i,s,a)]
            continue
        chosen.append((i,s,a));taken|=c
        if len(chosen)>=maximum:break
    return chosen
if __name__=="__main__":
    log,queue,maximum=sys.argv[1],sys.argv[2],int(sys.argv[3])
    solo=set(open(sys.argv[4]).read().split()) if len(sys.argv)>4 and os.path.exists(sys.argv[4]) else set()
    for i,s,a in pick(log,queue,maximum,solo):print(i,s,a)
