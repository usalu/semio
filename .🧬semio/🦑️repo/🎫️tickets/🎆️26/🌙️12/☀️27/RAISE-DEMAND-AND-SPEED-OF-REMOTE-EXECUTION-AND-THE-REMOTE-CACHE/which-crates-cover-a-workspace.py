"""🎯️ The fewest crates of one workspace whose check covers all that the whole workspace reaches (greedy, normal and build dependencies, features not looked at), at most 64 and 1,024 characters in all, the limits of `cargo carried --packages`. Usage, from the checkout root: nice -n 19 python3 -I which-crates-cover-a-workspace.py <workspace folder>"""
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
W=sys.argv[1];g={n:below([n]) for n in own[W]};left=set().union(*g.values());all_=len(left);pick=[]
while left and len(pick)<64:
    n=max(sorted(g),key=lambda n:len(g[n]&left));k=len(g[n]&left)
    if not k or len(','.join(pick+[n]))>1024:break
    left-=g[n];pick.append(n)
    if len(pick) in(1,2,5,10,20,40,64) or not left:print(len(pick),'crates cover',all_-len(left),'of',all_,'| last adds',k,file=sys.stderr)
print(len(pick),'crates cover',all_-len(left),'of',all_,file=sys.stderr);print(','.join(pick))
