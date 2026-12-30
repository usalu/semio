"""🔎️ m18 by its records in the store only: turn, ground, counts, journal head, healer orders of the last half hour. Asks no machine."""
import json,time,os,glob
S='/Users/Shared/semio-store/v1/origins/g1-m18/';H='/Users/Shared/semio-store/v1/fleet/heal/';f=lambda t:time.strftime('%d %H:%M:%S',time.localtime(t/1000)) if t else None
def rd(n):
    for _ in range(5):
        try:return json.load(open(S+n))
        except (OSError,ValueError): time.sleep(1)
    return {}
a,t=rd('activity.json'),rd('attest.json');q=t.get('queue') or {}
print(time.strftime('%H:%M:%S'),'stage',a.get('stage'),a.get('done'),a.get('total'),'progress',f(a.get('progressMs')),'last turn',round((a.get('turnMs') or 0)/1000),'STARTED',f(a.get('startedMs')))
print('attest age',round(time.time()-os.path.getmtime(S+'attest.json')),'s ground',t.get('publishGround'),'sync',t.get('sync'),'files',t.get('files'),'expected',t.get('expected'),'judged',t.get('manifestJudged'),'queue',{k:(len(v) if isinstance(v,list) else v) for k,v in q.items()},'resync',t.get('resync') or t.get('rebaseline'),'head',rd('head.json'))
for g in glob.glob(H+'audit/*.jsonl'):
    if '/._' in g: continue
    for l in open(g,errors='replace').read().split('\n')[-150:]:
        if '"peer":"g1-m18"' in l and json.loads(l)['atMs']>time.time()*1000-1800e3: r=json.loads(l);print('healer',f(r['atMs']),r['healer'],r['action'],r['outcome'],r['notice']['en'][:150])
print('wedged',[x for x in os.listdir(H+'wedged') if 'm18' in x] if os.path.isdir(H+'wedged') else None,'leases',[x for x in os.listdir(H+'leases') if 'm18' in x] if os.path.isdir(H+'leases') else None)
