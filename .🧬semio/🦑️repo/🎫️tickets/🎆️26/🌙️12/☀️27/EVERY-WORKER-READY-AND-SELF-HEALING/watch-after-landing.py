"""🚦️ Watches the workers after a landing of the readiness role, from published records only. `roles`: writes each change between ready and not ready with its length, each start of a role, each healer or collector action on the seven, and ends at once when one of the seven gets an order that ends its sync or its sync program starts anew; ends with a table. `putoff`: ends when a ready machine first puts a refresh off for lack of disk. Usage: watch-after-landing.py roles|putoff [minutes=40]"""
import json,os,re,sys,time
S='/Users/Shared/semio-store/v1/';A=S+'fleet/heal/audit/';seven=['g1-m02','g1-m06','g1-m08','g1-m11','g1-m17','g1-m20','g1-m22'];bad=('restart-replica','restart-wedged','rebaseline','direct-restart','adopt-code','sync-on','restart-ready');mode=sys.argv[1];end=time.time()+60*float(sys.argv[2] if len(sys.argv)>2 else 40);T=lambda s=None:time.strftime('%T',time.localtime(s))
def read(o,n):
    try:return json.load(open(f'{S}origins/{o}/{n}.json'))
    except (OSError,ValueError):return {}
M=[f'g1-m{i:02d}' for i in range(1,23) if os.path.exists(f'{S}origins/g1-m{i:02d}/host.json') and time.time()-os.path.getmtime(f'{S}origins/g1-m{i:02d}/host.json')<1200]
def say(*x):print(T(),*x,flush=True)
if mode=='putoff':
    seen=set()
    while time.time()<end:
        for o in M:
            r=read(o,'ready');f=r.get('refusal') or {}
            if r.get('ready') and f.get('code')=='disk-short' and o not in seen:
                seen.add(o);n=re.search(r'needs (\d+) MB free in \S+ but only (\d+) MB',f.get('en',''));say('PUT OFF',o,r.get('stage'),'needed',n and n[1],'MB, free',n and n[2],'MB, state',r['state'])
        if seen&{'g1-m16','g1-m20','g1-m02'}:sys.exit(0)
        time.sleep(20)
    say('time over, put off:',seen or 'none');sys.exit(0)
state={};since={};role={};down={};sync={o:read(o,'activity').get('startedMs') for o in seven};pos={f:os.path.getsize(A+f) for f in os.listdir(A) if not f.startswith('._')}
for o in M:
    r=read(o,'ready');state[o]=r.get('ready');role[o]=r.get('startedMs');since[o]=time.time()
say('start; not ready:',[o[3:] for o in M if not state[o]])
while time.time()<end:
    for o in M:
        r=read(o,'ready')
        if not r:continue
        if r.get('startedMs')!=role[o]:role[o]=r.get('startedMs');say(o,'readiness role started',T((role[o] or 0)/1000))
        if r.get('ready')!=state[o]:
            if state[o] is False:down.setdefault(o,[]).append(round((time.time()-since[o])/60,1));say(o,'READY again after',down[o][-1],'min')
            else:say(o,'NOT READY:',r.get('stage'),(r.get('refusal') or {}).get('code'),((r.get('degraded') or {}).get('en') or '')[-60:])
            state[o]=r.get('ready');since[o]=time.time()
    for o in seven:
        s=read(o,'activity').get('startedMs')
        if s and s!=sync[o]:say('ALARM sync program of',o,'started anew',T(s/1000));sys.exit(0)
    for f in os.listdir(A):
        if f.startswith('._'):continue
        try:
            z=os.path.getsize(A+f);p=pos.get(f,0)
            if z<=p:continue
            with open(A+f,'rb') as h:h.seek(p);b=h.read()
        except OSError:continue
        pos[f]=p+b.rfind(b'\n')+1
        for l in b[:b.rfind(b'\n')+1].split(b'\n'):
            try:e=json.loads(l)
            except ValueError:continue
            if e.get('peer') in seven and e.get('outcome')=='started' and e.get('action')!='heads-republish':
                say('healer',e['healer'],'->',e['peer'],e['action'],(e.get('notice') or {}).get('en','')[:140])
                if e['action'] in bad:say('ALARM');sys.exit(0)
    time.sleep(15)
say('end; minutes not ready:',down,'; still not ready:',{o[3:]:round((time.time()-since[o])/60,1) for o in M if not state[o]})
