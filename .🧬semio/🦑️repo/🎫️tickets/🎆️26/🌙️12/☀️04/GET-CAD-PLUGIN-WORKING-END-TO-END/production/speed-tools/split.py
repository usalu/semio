import json,sys,collections,re
ev=json.load(open(sys.argv[1]))
marks=sorted((e['ts'],e['name']) for e in ev if e.get('name') in('cap','arch','held'))
t0=marks[0][0] if marks else 0
print('marks ms from first:',[(n,round((t-t0)/1000,1)) for t,n in marks])
threads={(e['pid'],e['tid']):e['args']['name'] for e in ev if e.get('name')=='thread_name'}
profs={}
for e in ev:
    if e.get('name')=='Profile': profs[(e['pid'],e['id'])]={'thr':threads.get((e['pid'],e['tid']),'?'),'t':e['args']['data']['startTime'],'nodes':{},'s':[]}
for e in ev:
    if e.get('name')=='ProfileChunk':
        p=profs.get((e['pid'],e['id']))
        if not p: continue
        d=e['args']['data'];cp=d.get('cpuProfile',{})
        for n in cp.get('nodes',[]): p['nodes'][n['id']]=n
        for s,dt in zip(cp.get('samples',[]),d.get('timeDeltas',[])): p['t']+=dt; p['s'].append((p['t'],s,dt))
def window(a,b,label):
    print(f'{label}: {(b-a)/1000:.1f} ms wall')
    for p in profs.values():
        c=collections.Counter();top=collections.Counter()
        for t,s,dt in p['s']:
            if a<=t<b:
                f=p['nodes'].get(s,{}).get('callFrame',{});n=f.get('functionName','');u=f.get('url','')
                k='idle' if n=='(idle)' else 'gc' if n=='(garbage collector)' else 'program' if n=='(program)' else 'wasm' if n.startswith('wasm-function') or u.startswith('wasm') else 'js'
                c[k]+=dt
                if k in('js','program','wasm','gc'): top[(n or '(anon)')[:40] if k!='wasm' else 'wasm']+=dt
        busy=sum(v for k,v in c.items() if k!='idle')
        if busy>2000: print('   ',p['thr'],{k:round(v/1000,1) for k,v in c.items()},[(n,round(v/1000,1)) for n,v in top.most_common(6)])
m={}
for t,n in marks: m.setdefault(n,t)
if 'cap' in m and 'arch' in m: window(m['cap'],m['arch'],'capture request -> whole archive posted to the store worker')
if 'arch' in m: window(m['arch'],m.get('held',m['arch']+60000),'posted -> held by the store' if 'held' in m else 'posted +60 ms (no held mark)')
for a,b in [(float(x.split(':')[0]),float(x.split(':')[1])) for x in sys.argv[2:]]:
    window(m['cap']+a*1000,m['cap']+b*1000,f'cap+{a} .. cap+{b}')
