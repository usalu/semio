import json,sys,re,glob,collections
names={}
prof=json.load(open(sorted(glob.glob(sys.argv[1]))[int(sys.argv[2])]))
need=set()
for n in prof['nodes']:
    m=re.match(r'wasm-function\[(\d+)\]',n['callFrame']['functionName'])
    if m:need.add(int(m[1]))
for l in open('/private/tmp/p6/diagnose-x/function-names-00-12.txt',encoding='utf-8',errors='replace'):
    m=re.match(r'(\d+)\s+(?:→\s*)?(.*)',l)
    if m and int(m[1]) in need:names[int(m[1])]=m[2].strip()
def short(s):
    s=re.sub(r'semio_[a-z0-9_]*?(?=::)|semio_s_artifact[a-z0-9_]*','',s);s=re.sub(r'\[[0-9a-f]{16}\]','',s)
    d=0;o=''
    for c in s:
        if c=='<':d+=1
        if d<=1:o+=c
        if c=='>':d-=1
    return o[:150]
byid={n['id']:n for n in prof['nodes']};par={}
for n in prof['nodes']:
    for c in n.get('children',[]):par[c]=n['id']
def nm(n):
    f=n['callFrame']['functionName'];m=re.match(r'wasm-function\[(\d+)\]',f)
    return '#%s %s'%(m[1],short(names.get(int(m[1]),'?'))) if m else f or '(anon %s:%s)'%(n['callFrame']['url'][-14:],n['callFrame']['lineNumber'])
tm=collections.Counter()
for s,d in zip(prof['samples'],prof['timeDeltas'][1:]+[0]):tm[s]+=d
chains=collections.Counter()
for s,d in tm.items():
    if 'sha256_compress' not in nm(byid[s]):continue
    c=par.get(s);out=[]
    while c is not None and len(out)<14:
        n=nm(byid[c])
        if not any(k in n for k in ('sha256','Sha256','digest_update','::update')) : out.append(n[:80])
        c=par.get(c)
    chains[' < '.join(out[:6])]+=d
tot=sum(tm.values())
print('sha total s',round(sum(chains.values())/1e6,2))
for k,v in chains.most_common(6):print(round(v/1e6,2),k)
