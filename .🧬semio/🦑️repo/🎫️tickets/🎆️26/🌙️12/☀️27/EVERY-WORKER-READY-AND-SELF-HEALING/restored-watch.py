"""👀 Waits until every worker promoted the tools again after the flow-grant repair on 28 December, and names who stays behind. Reads published records only."""
import json,os,time,sys
S='/Users/Shared/semio-store/v1/origins/';W=['m02','m06','m08','m10','m11','m14','m15','m16','m17','m20','m21'];end=time.time()+1500;seen={}
def rec(o,n):
    try:return json.load(open(S+f'g1-{o}/{n}.json'))
    except Exception:return None
while time.time()<end:
    left=[]
    for o in W:
        v=rec(o,'serving');f=rec(o,'promotion-failure');r=(v or {}).get('verdict',{});x=next((l.split('library/')[-1][:150] for l in (f or {}).get('lines',[]) if 'not promoted:' in l),'')
        now=(r.get('reason'),(r.get('detail') or '')[:8],x)
        if seen.get(o)!=now: seen[o]=now;print(time.strftime('%H:%M:%S'),o,*now,flush=True)
        if r.get('reason')!='sealed': left.append(o)
    if not [o for o in left if o!='m08']: break
    time.sleep(10)
print('end, behind:',left)
for o in left: f=rec(o,'promotion-failure');print(o,time.strftime('%H:%M:%S',time.localtime(f['updatedMs']/1000)) if f else '-',seen[o])
