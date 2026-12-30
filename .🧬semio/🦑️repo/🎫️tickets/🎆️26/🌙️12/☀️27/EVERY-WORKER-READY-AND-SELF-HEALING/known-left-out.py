"""🕳️ The files the night's copy left out because their text was known somewhere (git or store) although their PATH is new: which of them are missing work. Leaves out caches, generated files, files a journal or git's tree of 25 December knows under that path (deleted since). Writes `known-left-out/<m>.json` {path: [sha256, bytes, mtimeMs]}. Usage: known-left-out.py"""
import collections,glob,json,os,re,subprocess,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';T=json.load(open(U+'left-out-as-known.json'));junk=re.compile(r'^units/|(^|/)sealed/|(^|/)(🗑️?generated|🤖️?generated|node_modules|target|dist|__pycache__|\.cache|\.venv|test-results|[^/]*⚡[^/]*cache)(/|$)|\.(lock|log|tmp)$|(^|/)\.[^/]*scratch|🏡️resident-fence|🚧️blockers/')
W={p for k in T.values() for p in k if not os.path.isfile(R+p) and not junk.search(p)};J=collections.defaultdict(list)
for g in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    if '/._' in g: continue
    for l in open(g,errors='replace'):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in W: J[p].append('"operation":"delete"' in l)
env={**os.environ,'GIT_CONFIG_COUNT':'1','GIT_CONFIG_KEY_0':'core.fsmonitor','GIT_CONFIG_VALUE_0':'false','GIT_OPTIONAL_LOCKS':'0'};old=set(subprocess.run(['git','ls-tree','-r','-z','--name-only','e44eaeaa8e4'],capture_output=True,cwd=R,env=env).stdout.decode().split('\0'))&W;os.makedirs(U+'known-left-out',exist_ok=True);cut=time.mktime((2026,12,14,0,0,0,0,0,-1))*1000
for m,k in T.items():
    c=collections.Counter();o={}
    for p,v in k.items():
        if p not in W: c['cache, generated or on live']+=1
        elif p in J: c['a journal knows the path: deleted since']+=1
        elif p in old: c['git had the path on 25 December: deleted since']+=1
        elif v[2]<cut: c['older than 14 December']+=1
        else: o[p]=v[:3];c['MISSING']+=1
    if o: json.dump(o,open(U+f'known-left-out/{m}.json','w'),ensure_ascii=False,indent=0)
    print(m,dict(c),'| tickets',sum('🎫️' in p for p in o),'|',collections.Counter('/'.join(p.split('/')[:3])[-44:] for p in o if '🎫️' not in p).most_common(4))
