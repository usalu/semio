import re,sys,time
log=sys.argv[1];interval=900
def stats():
    t=open(log,errors='replace').read()
    obs=[int(x) for x in re.findall(r'\((\d+) distinct source observations\)',t)]
    held=[int(x) for x in re.findall(r'while it held (\d+) MB',t)]
    return {"kills":len(re.findall(r'ended from outside',t)),"obs":max(obs,default=0),"granted":(re.findall(r'host capacity granted (\d+) MB',t) or [None])[-1],
     "peak":max(held,default=None),"shrink":[l[:200] for l in t.splitlines() if re.search(r'shrink',l,re.I)][-1:],"exit":re.findall(r'EXIT \d+',t)}
start=time.time();n=0;best=0;best_t=time.time();kills_at_best=0
while True:
    s=stats()
    if s["obs"]>best:best,best_t,kills_at_best=s["obs"],time.time(),s["kills"]
    stalled=time.time()-best_t>=1200 and s["kills"]>kills_at_best
    if time.time()-start>=interval*n or s["exit"] or stalled:
        print(f"RUN15 kills={s['kills']} peak_held={s['peak']}MB last_granted={s['granted']}MB max_observations={s['obs']} shrink={s['shrink'] or 'none'} {'STALL: observations flat 20 min while kills continue' if stalled else ''} {s['exit'] or ''}",flush=True);n+=1
        if stalled:best_t=time.time();kills_at_best=s["kills"]
    if s["exit"]:break
    time.sleep(60)
