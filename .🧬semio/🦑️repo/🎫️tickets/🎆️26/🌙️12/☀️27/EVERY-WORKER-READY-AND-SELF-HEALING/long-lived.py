"""🕰️ The long-lived programs of every machine with their start and, where published, whether they run the code on disk. Reads only the store. Usage: long-lived.py"""
import glob,json,os,time
O='/Users/Shared/semio-store/v1/origins/';now=time.time();T=lambda s:time.strftime('%d %H:%M',time.localtime(s))
def j(p):
    try:return json.load(open(p))
    except (OSError,ValueError):return {}
print('| Machine | record | build agent and its roles | behind the code on disk | graph service since | sync since | healer/mesh, others (older than 12 h) | tools |\n|---|---|---|---|---|---|---|---|')
for d in sorted(glob.glob(O+'g1-*/')):
    o=d.split('/')[-2];c=j(d+'sidecar-code.json')
    if not c or now-c['atMs']/1000>86400*2:continue
    R=c['roles'];st=[v['startedMs']/1000 for v in R.values() if v.get('startedMs')];late=[f"{k} (since {T((v.get('staleSinceMs') or 0)/1000)})" for k,v in R.items() if not v['current']]
    g=j(d+'grants.json');at=os.path.getmtime(d+'grants.json') if g else 0;gs=[T(at-x['ageSeconds']) for x in g.get('top',[]) if x.get('label')=='graph-service']
    s=j(d+'sidecars.json');old=[f"{x['name']} {T(x['startedMs']/1000)}" for x in s.get('roles',[]) if x.get('startedMs') and x.get('state')=='running' and now-x['startedMs']/1000>43200]
    a=j(d+'activity.json');p=j(d+'promoted.json')
    print('|',o[3:],'|',T(c['atMs']/1000),'|',T(min(st))+' to '+T(max(st)) if st else '-','|',', '.join(late) or 'none','|',', '.join(gs) or 'not in the list','|',T(a['startedMs']/1000) if a.get('startedMs') else '-','|',', '.join(old) or '-','|',T(p['promotedAtMs']/1000) if p else '-','|')
