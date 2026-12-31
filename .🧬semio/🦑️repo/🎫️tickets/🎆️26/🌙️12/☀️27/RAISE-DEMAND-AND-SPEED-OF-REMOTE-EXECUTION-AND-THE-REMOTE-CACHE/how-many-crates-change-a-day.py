"""📆️ Counts the crates of live, the crates whose Rust files or Cargo.toml were last written on each of the last seven days, and with them all crates that depend on them (normal and build dependencies, no dev-dependencies, features not looked at: an upper bound). A file written twice counts only on its last day, so older days come out too small. Reads only. Usage, from the checkout root: nice -n 19 python3 -I how-many-crates-change-a-day.py"""
import collections,json,os,re,subprocess,time
b=json.load(open('/Users/Shared/semio-store/v1/origins/g1-server/broken.json'));R=b['rows'];R=list(R.values()) if isinstance(R,dict) else R
print('board rows',collections.Counter((r.get('kind','rust?'),r.get('status')) for r in R).most_common())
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
print('live: packages',len(pk),'| own workspace roots',ws)
rev=collections.defaultdict(set)
for n,s in deps.items():
    for d in s:
        if d in pk:rev[d].add(n)
def closure(seed):
    seen=set(seed);q=list(seed)
    while q:
        for x in rev[q.pop()]:
            if x not in seen:seen.add(x);q.append(x)
    return seen
idx=collections.defaultdict(list)
for n,d in pk.items():idx[d.split('/📦️packages/')[0]].append(n)
def owner(p):
    d=os.path.dirname(p)
    while d:
        if d in idx:return idx[d]
        d=os.path.dirname(d)
    return []
now=time.time();day=collections.defaultdict(set);n=0
for root in('🧰️framework','✏️s','🌎️hub'):
    for dp,dn,fn in os.walk(root):
        dn[:]=[x for x in dn if x not in('node_modules','target','.cache','🗑️generated')]
        for x in fn:
            if x.endswith('.rs') or x=='Cargo.toml':
                try:a=(now-os.stat(os.path.join(dp,x)).st_mtime)/86400
                except OSError:continue
                n+=1
                if a<7:day[int(a)].update(owner(os.path.join(dp,x)))
print('Rust files and manifests',n)
for k in sorted(day):print(f'last written {k} to {k+1} days ago: crates {len(day[k])}, with dependents {len(closure(day[k]))}')
three=set().union(*[day[k] for k in range(3)]);print('three days: crates',len(three),'with dependents',len(closure(three)))
c=sorted(((len(closure([x]))-1,x) for x in pk),reverse=True);print('most dependents',c[:5],'| without any',sum(1 for x in c if x[0]==0))
