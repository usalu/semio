import os,re,json,collections,sys
S='/private/tmp/claude-501/s/289452926649/scratchpad';O='/Users/ueli/.l/3f08/st-agent-581eb8';F='🧰️framework'
T=[os.path.join('/Users/ueli/Documents/semio',x) for x in []]
def man(d):
    try:t=open(d+'/Cargo.toml',errors='replace').read()
    except OSError: return None
    sec=re.search(r'^\[lib\]\s*$(.*?)(?=^\[|\Z)',t,re.M|re.S);lib=(re.search(r'^path\s*=\s*"([^"]+)"',sec[1] if sec else '',re.M)or[0,'src/lib.rs'])[1];deps=[];sec=''
    for line in t.split('\n'):
        m=re.match(r'\s*\[([^\]]+)\]',line)
        if m: sec=m[1];q=re.match(r'(?:.*\.)?(?:build-)?dependencies\."?([\w-]+)',sec);continue
        if 'dev-dependencies' in sec: continue
        if 'dependencies' in sec:
            m=re.search(r'\bpath\s*=\s*"([^"]+)"',line)
            if m: deps.append((os.path.normpath(d+'/'+m[1]),'optional = true' in line))
    return os.path.normpath(d+'/'+lib),deps
root=O+'/🧰️framework/🔨️modules/🗺️surface/🧩️component/📦️packages/🦀️rust'
seen={};st=[root]
while st:
    d=st.pop()
    if d in seen: continue
    m=man(d);seen[d]=m and m[0]
    if m: st+=[p for p,_ in m[1]]
dirs={os.path.dirname(v)[len(O)+1:]:k for k,v in seen.items() if v}
print('surface closure crates (upper bound)',len(seen))
allm={}
D=json.load(open(S+'/freeze.json'))
cad=set()
L='/Users/ueli/.l/5986/x/p-42befdc4/m/u/l/p81a3cd/wasm32-wasip2/prototype/build'
for c in os.scandir(L):
    for u in os.scandir(c.path):
        o=u.path+'/out'
        if os.path.isdir(o):
            for f in os.scandir(o):
                if f.name.endswith('.d'):
                    t=open(f.path,errors='replace').read().replace('\\ ',' ')
                    cad|={x.split('.cache/w/0e673df008/')[1] for x in re.findall(r'\S*\.cache/w/0e673df008/\S+',t)}
cad={c.rstrip(':') for c in cad};print('files compiled into CAD',len(cad))
def crate(p):
    d=os.path.dirname(p)
    while d:
        if d in dirs: return d
        d=os.path.dirname(d)
R=collections.defaultdict(list)
import subprocess
for h,p,s in D:
    if not p.startswith(F): continue
    f=O+'/'+p
    cur=subprocess.run(['git','hash-object',f],capture_output=True).stdout.decode().strip() if os.path.exists(f) else ''
    if cur==h: R['already'].append(p);continue
    inS=crate(p) is not None;inC=p in cad
    R[('surface' if inS else '-')+('+CAD' if inC else '')].append((h,p))
for k,v in R.items(): print(k,len(v))
for h,p in R['surface+CAD']: print('  BOTH',p[-120:])
c=collections.Counter('/'.join(p.split('/')[2:6]) for h,p in R['surface']);[print('  surface',n,k) for k,n in c.most_common(20)]
json.dump({k:v for k,v in R.items() if k!='already'},open(S+'/surface.json','w'),ensure_ascii=False)
