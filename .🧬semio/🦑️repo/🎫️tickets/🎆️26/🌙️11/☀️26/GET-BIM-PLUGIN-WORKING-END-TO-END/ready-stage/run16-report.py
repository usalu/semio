import re,subprocess,sys,time
log=sys.argv[1];BUN='/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
JC='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/ready-stage/journal-count.ts'
start=time.time()
def journal():
    try:return subprocess.run([BUN,JC,str(int(start*1000))],capture_output=True,text=True,timeout=60).stdout.strip()
    except Exception as e:return str(e)
def stats():
    t=open(log,errors='replace').read()
    obs=[int(x) for x in re.findall(r'\((\d+) distinct source observations\)',t)]
    held=[int(x) for x in re.findall(r'while it held (\d+) MB',t)]
    restored=[int(x) for x in re.findall(r'\((\d+) restored owner checkpoints\)',t)]
    return dict(ended=len(re.findall(r'ended from outside',t)),obs=obs[-1] if obs else 0,peak=max(held,default=None),restored=max(restored,default=0),
      grant=(re.findall(r'host capacity granted (\d+) MB',t) or [None])[-1],shrink=[l[:160] for l in t.splitlines() if re.search(r'shrink',l,re.I)][-1:],
      ckpt=[l[:200] for l in t.splitlines() if 'checkpointWritten' in l or '[owner-checkpoint]' in l][-1:],exit=re.findall(r'EXIT \d+',t))
n=0;best=0;best_t=time.time()
while True:
    s=stats()
    if s['obs']>best:best,best_t=s['obs'],time.time()
    stalled=time.time()-best_t>=1200
    if time.time()-start>=900*n or s['exit'] or stalled:
        print(f"RUN16 obs={s['obs']} ended_lines={s['ended']} peak={s['peak']}MB grant={s['grant']} restored={s['restored']} shrink={s['shrink'] or 'none'} ckpt={s['ckpt'] or 'none'} warden={journal()} {'STALL 20min' if stalled else ''} {s['exit'] or ''}",flush=True);n+=1
        if stalled:best_t=time.time()
    if s['exit']:break
    time.sleep(60)
