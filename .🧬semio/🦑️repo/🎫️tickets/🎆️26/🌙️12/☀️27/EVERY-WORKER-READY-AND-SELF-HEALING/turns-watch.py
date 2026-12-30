"""⏱️ Watches the length of the sync turns of the machines that one healer order could rebaseline: every 30 minutes a table in `turns-2026-12-29.md`, and it ends at once when a turn lasts more than 7 minutes or a healer notes a machine as wedged. Reads published records only. A running turn is measured from the last `pause` or changed turn length."""
import json,os,time
S='/Users/Shared/semio-store/v1/origins/';H='/Users/Shared/semio-store/v1/fleet/heal/wedged/';T=os.path.dirname(os.path.abspath(__file__));W=['m01','m02','m03','m06','m08','m11','m12','m15','m17','m20','m22'];fresh={};val={};top={};end=time.time()+9*3600;nxt=0;out=T+'/turns-2026-12-29.md'
if not os.path.exists(out): open(out,'w').write('# Sync turns of the machines that do not send, 29 December\n\nLongest turn in each half hour, seconds; limit of the healers 600. `now` = how long the running turn lasts.\n\n| Time | '+' | '.join(W)+' |\n|---|'+'---|'*len(W)+'\n')
def f(x): return f'{x:.0f}'
while time.time()<end:
    for m in W:
        try:a=json.load(open(S+f'g1-{m}/activity.json'))
        except (OSError,ValueError): continue
        now=time.time()
        if a.get('stage') in('pause','sync-paused') or val.get(m)!=a.get('turnMs'): fresh[m]=now
        val[m]=a.get('turnMs');run=now-fresh.get(m,now);top[m]=max(top.get(m,0),(a.get('turnMs') or 0)/1000,run)
        if max(run,(a.get('turnMs') or 0)/1000)>420: print(time.strftime('%H:%M:%S'),f'ALARM g1-{m}: turn of {max(run,(a.get("turnMs") or 0)/1000):.0f} s, stage {a.get("stage")}',flush=True);raise SystemExit
    w=[n for n in os.listdir(H) if n.endswith('.json') and not n.startswith('._')]
    if w: print(time.strftime('%H:%M:%S'),'ALARM a healer notes as wedged:',*w,flush=True);raise SystemExit
    if time.time()>nxt:
        if nxt: open(out,'a').write('| '+time.strftime('%H:%M')+' | '+' | '.join(f(top.get(m,0)) for m in W)+' |\n');top={}
        nxt=time.time()+1800
    time.sleep(10)
