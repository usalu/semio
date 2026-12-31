"""💓️ Follows for <seconds> how old report and progress record of the named machines are, with stage, last round, free disk, load and the healer's pause; prints the start and end state and the oldest value between. Reads only. Usage: sync-pulse.py <seconds> <m06,m20>"""
import json,os,sys,time
S='/Users/Shared/semio-store/v1/';f=lambda t,k='%T':time.strftime(k,time.localtime(t/1000)) if t else '-'
def J(p):
    try:return json.load(open(p))
    except (OSError,ValueError):return {}
def row(m):
    O=S+f'origins/g1-{m}/';a,b,h=J(O+'attest.json'),J(O+'activity.json'),J(O+'host.json');l=J(S+f'fleet/heal/leases/g1-{m}.json')
    return {'report':round(time.time()-a.get('wallMs',0)/1000),'progress':round(time.time()-b.get('wallMs',0)/1000),'stage':b.get('stage'),'done':b.get('done'),'of':b.get('total'),'round_s':round((b.get('turnMs') or 0)/1000),'since':f(b.get('startedMs'),'%d. %T'),'ground':a.get('publishGround'),'free':round(h.get('disk',{}).get('freeBytes',0)/2**30,1),'load':h.get('cpu',{}).get('load',[None])[0],'pause_until':f(l.get('untilMs')) if l.get('action')=='pause' else 'none'}
M=sys.argv[2].split(',');old={m:[0,0] for m in M};end=time.time()+float(sys.argv[1])
for m in M:print(time.strftime('%T'),m,row(m),flush=True)
while time.time()<end:
    for m in M:
        r=row(m)
        for i,k in enumerate(('report','progress')):
            if r[k]<10**6:old[m][i]=max(old[m][i],r[k])
    time.sleep(3)
for m in M:print(time.strftime('%T'),m,row(m),'| oldest report, progress:',old[m])
