import json,sys,collections
ev=json.load(open(sys.argv[1]))
threads={(e['pid'],e['tid']):e['args']['name'] for e in ev if e.get('name')=='thread_name'}
profs={}
for e in ev:
    if e.get('name')=='Profile': profs[(e['pid'],e['id'])]={'tid':e['tid'],'pid':e['pid'],'nodes':{},'self':collections.Counter()}
for e in ev:
    if e.get('name')=='ProfileChunk':
        p=profs.get((e['pid'],e['id']))
        if not p: continue
        d=e['args']['data'];cp=d.get('cpuProfile',{})
        for n in cp.get('nodes',[]): p['nodes'][n['id']]=n
        for s,dt in zip(cp.get('samples',[]),d.get('timeDeltas',[])): p['self'][s]+=dt
for k,p in profs.items():
    total=sum(p['self'].values())
    busy=collections.Counter();kind=collections.Counter()
    for s,t in p['self'].items():
        f=p['nodes'].get(s,{}).get('callFrame',{})
        name=f.get('functionName','');url=f.get('url','').split('/')[-1]
        if name in('(idle)','(program)'):kind[name]+=t;continue
        kind['wasm' if url.startswith('wasm') or name.startswith('wasm-function') or f.get('codeType')=='wasm' else 'gc' if name=='(garbage collector)' else 'js']+=t
        busy[(name,url)]+=t
    if total<20000: continue
    print(threads.get((p['pid'],p['tid'])),'total ms',total//1000,{a:b//1000 for a,b in kind.items()})
    for (n,u),t in busy.most_common(25): print('   ',t//1000,n[:120],u[:40])
