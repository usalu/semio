"""🧺️ Splits the check of one workspace into calls that each reach at most <size> crates of the repository: opens a call with the crate that adds most, then adds the crates that bring the most unseen ones for the least growth, at most 64 names and 1,024 characters a call. One call over 4,276 crates left calm memory on g1-m21 after a minute, before it had compiled 30 (31 December, 03:58). Prints one call a line: reached, new, names. Usage, from the checkout root: nice -n 19 python3 -I split-a-check-into-calls.py <workspace folder> <size>"""
import collections,json,os,re,subprocess,sys,time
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
W,size=sys.argv[1],int(sys.argv[2]);g={n:below([n]) for n in own[W]};left=set().union(*g.values());all_=len(left);k=0;total=0
while left and k<40:
    n=max(sorted(g),key=lambda n:len(g[n]&left)/(len(g[n])**.5));names=[n];got=set(g[n]);
    if not got&left:break
    while len(names)<64:
        c=[(len(g[x]&left-got),len(got|g[x]),x) for x in g if x not in names];c=[(a/(b-len(got)+20),a,x) for a,b,x in c if a and b<=size and len(','.join(names+[x]))<=1024]
        if not c:break
        x=max(c)[2];names.append(x);got|=g[x]
    new=got&left;left-=got;k+=1;total+=len(got);print(len(got),len(new),','.join(names))
    if len(new)<5:break
print(k,'calls reach',all_-len(left),'of',all_,'| crates checked in all',total,'| about',round((total*.56+k*60)/3600,1),'h at 0.56 s',file=sys.stderr)
