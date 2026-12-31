"""🧮️ What one pass over all crates costs, workspace by workspace: for each of live's workspaces the crates of the repository it must check (its own and all they depend on, no dev-dependencies, features not looked at), times the seconds per crate and the start-up per call measured on 31 December. Outside crates are inside the measured seconds, since those were divided by all lines cargo printed only for the same kind of call: an estimate, not a measurement. Usage, from the checkout root: nice -n 19 python3 -I what-a-pass-costs.py"""
import collections,json,os,re,subprocess,time
fs=[f for f in subprocess.run(['git','ls-files','-z'],capture_output=True).stdout.decode().split('\0') if f.endswith('Cargo.toml') and '🧫️fixtures' not in f and '🎫️tickets' not in f and os.path.exists(f)]
pk={};deps={};ws=0
for f in fs:
    t=open(f,errors='replace').read();ws+=bool(re.search(r'(?m)^\[workspace\]',t));m=re.search(r'(?ms)^\[package\].*?^name *= *"([^"]+)"',t)
    if not m:continue
    n=m.group(1);pk[n]=os.path.dirname(f);sec='';s=set()
    for l in t.split('\n'):
        h=re.match(r'\[(.+)\]\s*$',l)
        if h:
            sec=h.group(1);q=re.search(r'(?:^|\.)(?:build-)?dependencies\.["\']?([\w-]+)',sec)
            if q and 'dev-' not in sec:s.add(q.group(1))
        elif 'dev-' not in sec and re.search(r'(^|\.)(build-)?dependencies$',sec):
            q=re.match(r'["\']?([\w-]+)["\']?\s*[.=]',l)
            if q:s.add(q.group(1))
    deps[n]=s

T={f:open(f,errors='replace').read() for f in fs};roots={os.path.dirname(f) for f,t in T.items() if re.search(r'(?m)^\[workspace\]',t)};own=collections.defaultdict(list)
for n,d in pk.items():
    m=re.search(r'(?m)^workspace *= *"([^"]+)"',T[d+'/Cargo.toml' if d else 'Cargo.toml'].split('[dependencies]')[0]);w=os.path.normpath(os.path.join(d,m.group(1))) if m else d
    if not m:
        while w not in roots and w:w=os.path.dirname(w)
    own[w or '.'].append(n)
def below(seed):
    seen=set(seed);q=list(seed)
    while q:
        for x in deps.get(q.pop(),()):
            if x in pk and x not in seen:seen.add(x);q.append(x)
    return seen
G={w:below(v) for w,v in own.items()};size={w:len(v) for w,v in G.items()};total=sum(size.values());z=sorted(size.values());print(len(pk),'packages,',len(own),'workspaces | crates to check per workspace: median',z[len(z)//2],'largest',z[-1],'| sum over all calls',total)
for sec,up in((.28,34),(.5,60),(.85,94)):print(f'{sec} s a crate, {up} s start-up: {total*sec/3600:.1f} h + {len(own)*up/3600:.1f} h = {(total*sec+len(own)*up)/3600:.1f} h for one pass')
order=sorted(own,key=lambda w:-len(own[w]));seen=set();cum=0
for i,w in enumerate(order,1):
    seen|=G[w];cum+=size[w]*.5+60
    if i in(1,5,10,20,40,80,150):print(f'the {i} largest workspaces touch {len(seen)} crates ({100*len(seen)/len(pk):.0f} %) in about {cum/3600:.1f} h')
left=set(pk);cum=0;k=0
while left:
    w=max(own,key=lambda w:len(G[w]&left)/(size[w]*.5+60));g=G[w]&left
    if not g:break
    left-=g;cum+=size[w]*.5+60;k+=1
    if k<=10:print(f'  call {k}: {w} | own {len(own[w])}, checks {size[w]}, new {len(g)}')
    if k in(1,5,10,20,40) or not left:print(f'best order: after {k} calls {len(pk)-len(left)} crates seen ({100*(len(pk)-len(left))/len(pk):.0f} %) in about {cum/3600:.1f} h')
    if cum>12*3600 and k>60:print('stopped at',k,len(pk)-len(left),round(cum/3600,1),'h');break
