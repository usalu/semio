"""👷️ Which Macs run their agent on current code: start of the agent, the code it runs, the code on its disk, whether both are the hub's, and readiness, from the published records. Reads only. Usage: agents-after-landing.py [<HH:MM of the landing, today>]"""
import glob,json,sys,time
O='/Users/Shared/semio-store/v1/origins/';J=lambda p:json.load(open(p));f=lambda ms:time.strftime('%d. %T',time.localtime(ms/1000))
t=time.mktime(time.strptime(time.strftime('%Y-%m-%d ')+sys.argv[1],'%Y-%m-%d %H:%M'))*1000 if len(sys.argv)>1 else 0
hub=J(O+'g1-server/sidecar-code.json')['roles'].get('agent',{});print(time.strftime('%T'),'hub runs',hub.get('running'),'on disk',hub.get('disk'))
for p in sorted(glob.glob(O+'g1-m*/sidecar-code.json')):
    d=J(p);m=p.split('/')[-2]
    if time.time()-d['atMs']/1000>1800:continue
    a=d['roles'].get('agent')
    if not a:print(m,'no agent row');continue
    try:r=J(O+m+'/ready.json');ready=f"{r['ready']} {r['state']} {round(time.time()-r['updatedMs']/1000)} s old"
    except (OSError,ValueError,KeyError):ready='?'
    print(m,'since',f(a['startedMs']),'AFTER' if a['startedMs']>t else 'before','| runs',a['running'],'disk',a['disk'],'| as hub:','yes' if a['running']==hub.get('running') else 'disk only' if a['disk']==hub.get('disk') else 'own code','| ready',ready)
