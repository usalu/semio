import json,subprocess,sys,time
out=open(sys.argv[1],'a')
n=int(sys.argv[2]);gap=int(sys.argv[3])
def run(*a):
    r=subprocess.run(['repo',*a,'--json'],capture_output=True,text=True)
    t=r.stdout;i=t.find('{');return json.loads(t[i:])
for i in range(n):
    t0=time.time()
    try:
        c=run('capacity','status');l=run('leases','status')
        a=l['admission']
        rec={'at':int(t0),'headroom':a['headroomMegabytes'],'floor':a['floorMegabytes'],
         'grants':[{k:g.get(k) for k in('operation','pid','jobs','heldSeconds','reservedMegabytes','observedMegabytes')} for g in a['grants']],
         'waiters':[{k:w.get(k) for k in('operation','pid','needMegabytes','waitedSeconds','reason')} for w in a['waiters']],
         'host':{k:c['host'].get(k) for k in('availableMegabytes','totalMegabytes','load','pressure','swapUsedMegabytes','compressedMegabytes')},
         'eval':{k:c['evaluation'].get(k) for k in('headroomMegabytes','reachableMegabytes','unmanagedMegabytes','unrealizedMegabytes','binding','loadRoom')},
         'idle':len(c['idleGrants']),'unitWaits':len(c['unitWaits']),'warden':{k:c['warden'].get(k) for k in('level','hold','suspended')}}
    except Exception as e: rec={'at':int(t0),'error':str(e)}
    out.write(json.dumps(rec)+'\n');out.flush()
    time.sleep(max(0,gap-(time.time()-t0)))
