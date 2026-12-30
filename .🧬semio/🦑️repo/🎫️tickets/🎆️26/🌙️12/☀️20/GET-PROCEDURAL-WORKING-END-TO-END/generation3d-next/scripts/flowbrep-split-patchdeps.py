import re,os,collections
B=open('apply-b.sh').read();C=open('apply-c.sh').read()
def lst(t,v): return re.search(v+r'="\n(.*?)\n"',t,re.S)[1].split()
res=collections.defaultdict(set); touch=collections.defaultdict(list); order=[]
M=('⏳️staged','🗺️planes','〽️paths','🧲️selection','🍰️slicing','🕳️holes'); O=('🔶️','🔪️','🧲️features','📏️','🛟️')
for label,v,t in (('B','PATCHES_B',B),('C','PATCHES_C',C)):
    for e in lst(t,v):
        k,n=e.split(':');n=n.rstrip('?')
        p={'3d':'.','2d':'../generation2d-next','flow':'../flow-extensions-next'}[k]+f'/{n}.patch'
        if not os.path.exists(p): continue
        cur=None
        for line in open(p,encoding='utf-8'):
            if line.startswith('+++ '):
                f=line[4:].split('\t')[0].strip(); cur=None
                if '🧩️extensions/📐️brep/' in f:
                    r=f.split('🧩️extensions/📐️brep/')[1]
                    if r.startswith('🧪️') or r.startswith('🏷️') or r.startswith('🌐️') or r.startswith('〰️') or r.startswith('🥽️') or r.startswith('📐️'): continue
                    g='modelling' if r.startswith(M) else 'operators' if r.startswith(O) else 'root'
                    cur=(g,r); touch[f'{label}:{n}'].append(r)
                continue
            if cur and line.startswith('+'):
                for c in re.findall(r'(?<![\w:.])(semio_[a-z0-9_]+|neural_engine|flow_extension_sdk|flow|pack)::',line): res[cur[0]].add((c,n))
for k,v in touch.items(): print(k,v)
for g,s in res.items():
    d=collections.defaultdict(list)
    for c,n in s:d[c].append(n)
    print('##',g,{c:sorted(set(x)) for c,x in d.items()})
