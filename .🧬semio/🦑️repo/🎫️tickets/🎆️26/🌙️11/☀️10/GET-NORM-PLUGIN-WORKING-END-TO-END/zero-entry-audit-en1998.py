import importlib.util, json, glob, sys, copy, collections
s=importlib.util.spec_from_file_location('live','🔮️oracles/🚦️check-outcome/🐍️.py'); m=importlib.util.module_from_spec(s); sys.modules['live']=m; s.loader.exec_module(m)
_b=m.slope_bishop; _c={}
def cached(*a,**k):
    q=repr((a,k))
    if q not in _c: _c[q]=_b(*a,**k)
    return copy.deepcopy(_c[q])
m.slope_bishop=cached
docs=sorted(set(glob.glob('🧪️tests/🧫️fixtures/🚦️check-outcome/*/🔣️.json')+glob.glob('🧪️tests/🧫️fixtures/🎪️showcase/**/*.json',recursive=True)))
RANK={'fail':3,'unverifiedBasis':2,'warning':1,'pass':0,'info':0,'notApplicable':0}
def rows(d): return {r['id']:(r['status'],r['utilization']) for r in m.evaluate(d)}
loud=set()
found=collections.defaultdict(lambda:[0,None]); crash=collections.Counter(); worse=collections.defaultdict(lambda:[0,None])
import re, signal, traceback
class Slow(Exception): pass
def late(*_): raise Slow(' < '.join(f'{f.name}:{f.lineno}' for f in traceback.extract_stack()[-4:-1]))
signal.signal(signal.SIGALRM,late)
norm=lambda k:'.'.join(k.split('.'))
def leaves(o,p=()):
    if isinstance(o,dict):
        for k,v in o.items(): yield from leaves(v,p+(k,))
    elif isinstance(o,list):
        for i,v in enumerate(o): yield from leaves(v,p+(i,))
    elif isinstance(o,(int,float)) and not isinstance(o,bool) and o!=0: yield p
for path in docs:
    d=json.load(open(path,encoding='utf-8'))
    if 'site' not in d: continue
    base=rows(d)
    ids=set()
    for t in d.values():
        if isinstance(t,list):
            for e in t:
                if isinstance(e,dict): ids.add(str(e.get('id')))
                for v in (e.values() if isinstance(e,dict) else ()):
                    if isinstance(v,list): ids|={str(x.get('id')) for x in v if isinstance(x,dict)}
    gen=lambda k:'.'.join('*' if any(q in ids for q in (seg,*seg.split('-'))) else seg for seg in k.split('.'))
    seen=set()
    count=collections.Counter(); print(path,file=sys.stderr,flush=True)
    for p in leaves(d):
        g0='.'.join('[]' if isinstance(q,int) else str(q) for q in p); count[g0]+=1
        if count[g0]>2: continue
        g=copy.deepcopy(d); o=g
        for q in p[:-1]: o=o[q]
        o[p[-1]]=0 if isinstance(o[p[-1]],int) else 0.0
        field='.'.join(str(q) if not isinstance(q,int) else '[]' for q in p)
        signal.alarm(4)
        try: now=rows(g)
        except Slow as e: crash[(field,'hangs '+str(e))]+=1; continue
        except Exception as e: crash[(field,type(e).__name__)]+=1; continue
        finally: signal.alarm(0)
        noted=any(RANK[v[0]]>RANK[base[k][0]] or v[1]>base[k][1]+1e-9 for k,v in now.items() if k in base) or any(k not in base and RANK[v[0]]>=2 for k,v in now.items())
        if noted: loud.add((path,field)); continue
        for k,(st,u) in base.items():
            if k not in now:
                key=(field,gen(k),'vanishes'); found[key][0]+=1; found[key][1]=found[key][1] or (path.split('/')[-2],st,round(u,3)); continue
            st2,u2=now[k]
            if st2 in('notApplicable',) and st!='notApplicable': key=(field,gen(k),'notApplicable')
            elif st2 in('pass','unverifiedBasis','warning') and u2<u-1e-9: key=(field,gen(k),'better')
            elif st2=='fail' and u2>u+1e-9 and u2>=1e6: key=(field,gen(k),'blown')
            else: continue
            f=found[key]; f[0]+=1; f[1]=f[1] or (path.split('/')[-2],st,round(u,3),st2,round(u2,3))
json.dump([[*k,*v] for k,v in found.items()],open(sys.argv[1],'w'))
print(len(docs),'docs',len(found),'pairs; crashes',dict(crash))
for kind in('vanishes','notApplicable','better','blown'):
    print('##',kind)
    by=collections.defaultdict(list)
    for (f,k,x),v in sorted(found.items()):
        if x==kind: by[f].append((k.replace('en1998.',''),v[1][1:]))
    for f,l in by.items(): print(' ',f,'|',' ; '.join(f'{k} {v}' for k,v in l[:7]),'…+%d'%(len(l)-7) if len(l)>7 else '')
