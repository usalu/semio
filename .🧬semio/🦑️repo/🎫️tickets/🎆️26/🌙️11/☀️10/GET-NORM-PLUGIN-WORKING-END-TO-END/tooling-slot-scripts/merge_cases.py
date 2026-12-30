import json,os,shutil,subprocess,sys
S='/private/tmp/claude-501/s/630522798485/scratchpad';W='/Users/ueli/Documents/semio'
g={'__name__':'m'};sys.argv=['x'];exec(open(S+'/slot.py').read().replace("C=S+'/slot'","C=S+'/probe'"),g)
files=json.load(open(S+'/slotfiles.json'));T=g['T']
P=[p for p in files['twin-required'] if p.endswith('cases.json')][0]
def variant(n):
    shutil.rmtree(S+'/probe',ignore_errors=True);os.makedirs(os.path.dirname(S+'/probe/'+P));shutil.copy2(W+'/'+P,S+'/probe/'+P)
    subprocess.run(['git','-C',S+'/probe','init','-q'])
    r=g['git']('--include=*cases.json',f'{T}/{n}.patch');assert r.returncode==0,(n,r.stderr)
    return open(S+'/probe/'+P).read()
base=open(W+'/'+P).read();j=json.loads(base)
V={n:json.loads(variant(n)) for n in ('twin-required','compliance-twins-and-string-lengths','twin-cases-wirejson')}
print(type(j).__name__,list(j)[:8] if isinstance(j,dict) else len(j),'indent sample',repr(base[:120]))
def diff(a,b,path=()):
    if isinstance(a,dict) and isinstance(b,dict):
        for k in {**a,**b}:
            if k not in a: yield path+(k,),'add',b[k]
            elif k not in b: yield path+(k,),'del',None
            else: yield from diff(a[k],b[k],path+(k,))
    elif isinstance(a,list) and isinstance(b,list) and all(isinstance(x,dict) and ('id' in x or 'name' in x) for x in a+b):
        key=lambda x:x.get('id',x.get('name'))
        yield from diff({key(x):x for x in a},{key(x):x for x in b},path+('[]',))
    elif a!=b: yield path,'set',b
for n,v in V.items():
    for p,op,val in diff(j,v): print(n[:12],op,p,str(val)[:60].replace('\n',' '))

def lines(text):
    out={}
    for l in text.split('\n'):
        t=l.rstrip(',')
        if t.startswith('{"name"'):
            try:out[json.loads(t)['name']]=t
            except Exception:
                t=t[:t.rfind(']')] if t.endswith(']') else t
                try:out[json.loads(t)['name']]=t
                except Exception:pass
    return out
bl=lines(base);merged=base;changes={};adds=[]
for n,v in V.items():
    vt=variant(n);vl=lines(vt)
    print(n[:12],'case lines',len(vl),'of',len(json.loads(vt)['cases']))
    for k,t in vl.items():
        if k not in bl: adds.append((k,t))
        elif t!=bl[k]:
            assert k not in changes,k;changes[k]=t
for k,t in changes.items(): assert merged.count(bl[k])==1;merged=merged.replace(bl[k],t)
last=list(bl)[-1];anchor=changes.get(last,bl[last])
merged=merged.replace(anchor,anchor+''.join(',\n'+t for _,t in adds))
m=json.loads(merged);names=[c['name'] for c in m['cases']]
exp={c['name']:c for c in j['cases']}
for v in V.values():
    for c in v['cases']:
        if c['name'] not in {x['name'] for x in j['cases']} or c!={x['name']:x for x in j['cases']}[c['name']]: exp[c['name']]=c
assert {c['name']:c for c in m['cases']}==exp and len(names)==len(set(names)) and m['jsonRoundTrips']==j['jsonRoundTrips']
open(S+'/cases.merged.json','w').write(merged);print('merged cases',len(j['cases']),'->',len(names),'changed',list(changes),'added',[k for k,_ in adds])
