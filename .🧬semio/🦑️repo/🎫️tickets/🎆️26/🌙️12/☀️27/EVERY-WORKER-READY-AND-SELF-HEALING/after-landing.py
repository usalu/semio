"""🚦️ After a landing: each worker's readiness role (start, state, withheld, record age), its file waits, and how each cache partition lies on its disk (image mounted, image not mounted, plain folder). Reads only. Usage: after-landing.py"""
import json,os,time
S='/Users/Shared/semio-store/v1/origins/';now=time.time()
def j(m,n):
    try:return json.load(open(f'{S}{m}/{n}.json'))
    except(OSError,ValueError):return {}
for m in sorted(os.listdir(S)):
    r=j(m,'ready')
    if not r or now-r['updatedMs']/1000>3600:continue
    print(m[3:],'ready' if r['ready'] else 'NOT READY',r['state'],r.get('stage') or '-','| role since',time.strftime('%T',time.localtime(r['startedMs']/1000)),'| record',round(now-r['updatedMs']/1000),'s |',(r.get('degraded')or{}).get('capabilitiesWithheld'),str((r.get('degraded')or{}).get('missing'))[:80],'| queue',(j(m,'attest').get('queue')or{}).get('checkout'))
print()
for m in sorted(os.listdir(S)):
    p=j(m,'partitions')
    if not p or now-p['atMs']/1000>7200:continue
    print(m[3:],time.strftime('%T',time.localtime(p['atMs']/1000)),' '.join(f"{x['name']}:{(x['store']['backing'] if x['store']['backing']!='none' else 'PLAIN')+('+mounted' if x['store']['mounted'] else '-unmounted')}{'' if x['store']['receipt']=='readable' else '/receipt-'+x['store']['receipt']}" for x in p['partitions'] if len(x['name'])==1 and x.get('store')))
