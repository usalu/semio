"""🎯️ Picks the test files that import the changed programs of a stage most directly and were not run. Usage: pick-direct-tests.py <stage> <final list.md> <count> <out.json> [endings to leave out]"""
import json,os,re,subprocess,sys,collections
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/')
d=json.load(open(S+sys.argv[1]+'/stage.json'));ran=set(re.findall(r'^- `([^`]+)`',open(sys.argv[2],encoding='utf8').read(),re.M))
prog=[p for p in d['bases'] if '/🧪️tests/' not in p and re.search(r'\.(ts|mts|mjs|js)$',p) and os.path.exists(R+p) and not p.endswith('.d.mts')]
banned=[b.replace('🧪️tests`: ','') for b in re.findall(r'^\| `([^`]+)`',open(R+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/banned-tests.md',encoding='utf8').read(),re.M)]
hits=collections.defaultdict(set);unit=collections.Counter();changed=set(prog)
for top in ('🧰️framework',):
    for a,ds,fs in os.walk(R+top):
        ds[:]=[x for x in ds if x not in('node_modules','.cache','🗑️generated','target','dist')]
        for f in fs:
            if not f.endswith('.ts') or f.endswith('.d.ts'):continue
            q=os.path.relpath(a+'/'+f,R)
            if '/🧪️tests/' not in q:continue
            try:t=open(R+q,encoding='utf8').read()
            except Exception:continue
            if not re.search(r'\b(test|describe|it)(\.\w+)?\(|defineTestAdapter',t):continue
            for m in re.finditer(r'''(?:from\s*|import\s*\(\s*|import\s*|new URL\(\s*)["'](\.[^"']+)["']''',t):
                x=os.path.normpath(os.path.join(os.path.dirname(q),m[1]))
                if x in changed:hits[q].add(x)
for q,v in hits.items():
    for x in v:unit[x]+=1
skip=sys.argv[5:]
bad=lambda q:any(q.endswith(s) for s in skip) or any(b in q or q.endswith(b) for b in banned) or '🥾️entry' in q or '🔁️replica' in q
left=[q for q in hits if q not in ran and not bad(q)]
score=lambda q:(-sum(1/unit[x] for x in hits[q]),q)
picked=[];covered=set()
while left and len(picked)<int(sys.argv[3]):
    q=min(left,key=lambda q:(-len(hits[q]-covered),)+score(q));left.remove(q);picked.append(q);covered|=hits[q]
json.dump(picked,open(sys.argv[4],'w'),ensure_ascii=False,indent=1)
print('changed programs',len(prog),'| tests importing one directly',len(hits),'| already run',sum(q in ran for q in hits),'| banned or replica',sum(bad(q) for q in hits),'| left after picking',len(left))
for q in picked:print(len(hits[q]),q[-100:])
