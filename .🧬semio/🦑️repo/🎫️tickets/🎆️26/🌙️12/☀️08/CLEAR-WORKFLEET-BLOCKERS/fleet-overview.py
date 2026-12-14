import json,time,glob
now=time.time()
for p in sorted(glob.glob('/Users/Shared/semio-store/v1/origins/*/attest.json')):
    o=p.split('/')[-2];d=p.rsplit('/',1)[0]
    def read(name):
        try:return json.load(open(d+'/'+name))
        except Exception:return {}
    a=read('attest.json')
    if 'daemonDigest' not in a: print(o,'unreadable');continue
    x=read('activity.json');r=read('retired.json');q=read('ready.json')
    act=f"{x['stage']} for {round((x['wallMs']-x['sinceMs'])/1000)}s turn {x.get('turnMs')}ms done {x.get('done')}/{x.get('total')} seen {round(now-x['wallMs']/1000)}s" if x else '-'
    print(o,a['daemonDigest'][:8],'queue',a['queue'].get('incoming'),'age',round(now-a['wallMs']/1000),'R' if r.get('retired') else 'A',q.get('stage'),q.get('ready'),'|',act,[f['kind'] for f in (a.get('failures') or [])][:4])
