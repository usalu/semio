import os,json,time,hashlib,collections,difflib,subprocess
from concurrent.futures import ThreadPoolExecutor
st='/Volumes/semio-store/v1'; since=(time.time()-14*3600)*1000; H=collections.defaultdict(list); fs=[]
for o in os.listdir(st+'/origins'):
    d=f'{st}/origins/{o}/segments'
    if os.path.isdir(d): fs+=[e.path for e in os.scandir(d) if not e.name.startswith('._') and e.stat().st_mtime>time.time()-30*3600]
def rd(f):
    r=[]
    for l in open(f,encoding='utf8',errors='ignore'):
        if '"put"' not in l or not('plugins/' in l or 'modules/' in l): continue
        try: x=json.loads(l)
        except ValueError: continue
        p=str(x.get('path'))
        if p.startswith(('✏️s/🔌️plugins/','🧰️framework/')) and p.endswith(('.rs','.toml','.ts')) : r.append(x)
    return r
with ThreadPoolExecutor(8) as ex:
    for r in ex.map(rd,fs):
        for x in r: H[x['path']].append(x)
def T(s):
    try: return open(f'{st}/blobs/{s[:2]}/{s}',encoding='utf8').read()
    except Exception: return None
c=collections.Counter(); out=[]
for p,r in H.items():
    r.sort(key=lambda x:x['hlc']); m=[i for i,x in enumerate(r) if x['hlc'].endswith('-g1-m17')]
    if not m or m[-1]==len(r)-1 or int(r[m[-1]]['hlc'][:13])<since or '/📏️layout/' in p: continue
    own=r[m[-1]]['sha256']; later=r[m[-1]+1:]
    if own in [x.get('base') for x in later]: c['built on ours']+=1; continue
    if not os.path.isfile(p): c['absent']+=1; continue
    b=open(p,'rb').read()
    if hashlib.sha256(b).hexdigest()==own: c['ours on disk']+=1; continue
    base=T(r[m[-1]].get('base') or ''); ours=T(own); live=b.decode(errors='replace')
    if ours is None: c['no blob']+=1; continue
    mine=[l for l in ours.splitlines() if l.strip() and (base is None or l not in set(base.splitlines()))]; L=set(live.splitlines())
    lost=[l for l in mine if l not in L]
    if not lost: c['nothing lost']+=1; continue
    out.append((len(lost),len(mine),later[-1]['hlc'][21:],p,own))
out.sort(reverse=True); print(dict(c),len(out),'with lost lines')
json.dump(out,open('/private/tmp/claude-501/s/656240195805/scratchpad/silent.json','w'),ensure_ascii=False)
for n,k,o,p,s in out[:45]: print(f'{n}/{k}',o,p.replace('✏️s/🔌️plugins/','')[:60],'…',p[-75:])
