import importlib.util,json,os,pathlib,time,collections
M=next(pathlib.Path('/private/tmp/claude-501/s/857877903141/scratchpad/stage/tree').glob('*/*/*/*/*/🩻️fleet-facts'))
s=importlib.util.spec_from_file_location('o',M/'🧪️tests/🔮️oracle/🐍️.py');o=importlib.util.module_from_spec(s);s.loader.exec_module(o)
D=json.loads((M/'🧬️schema/🔣️.json').read_text())['definitions'];P=D['Policy']['const'];W=D['Warnings']['const']
R=pathlib.Path('/Users/Shared/semio-store/v1/origins');t=time.time();now=int(t*1000);c=collections.Counter();dig=collections.defaultdict(list)
def f(m,n):
    p=R/m/n
    if not p.exists(): return None
    return {"$raw":p.read_text('utf-8','replace')} if p.stat().st_size<=P['maximumBytes'].get(n[:-5],1<<20) else {"$bytes":p.stat().st_size}
def j(m,n):
    x=f(m,n)
    try: return json.loads(x['$raw'])
    except Exception: return {}
for m in sorted(os.listdir(R)):
    fs={n:v for n in('ready.json','retired.json','serving.json') if (v:=f(m,n)) is not None}
    v,why=o.verdict(fs,now,P);c[v]+=1;r=j(m,'ready.json');a=(now-r['updatedMs'])/6e4 if 'updatedMs' in r else None
    h=j(m,'host.json');me=j(m,'memory.json');pr=j(m,'promoted.json');w=j(m,'waiters.json')
    if v in('ready','limited'): dig[pr.get('digest','-')[:8]].append(m)
    age='-' if a is None else f'{a:.0f} min' if a<180 else f'{a/1440:.1f} d'
    fresh=lambda x,k:k in x and now-x[k]<P['silentAfterMs']
    print(f"{m:10}{v:10}{why:16}{age:>8}  disk {h['disk']['freeBytes']>>30 if fresh(h,'atMs') else '-':>4} GiB  mem {me.get('level','-') if fresh(me,'atMs') else '-':8} waits {w.get('count','-') if fresh(w,'atMs') else '-':>3}  {pr.get('digest','-')[:8]} behind={pr.get('behindSinceMs') is not None}")
print(dict(c),'silentAfter min',P['silentAfterMs']/6e4,{k:len(v) for k,v in dig.items()},f'{time.time()-t:.2f} s')
print([(x['code'],x['severity'],x['effect'],x['command']) for x in W])
