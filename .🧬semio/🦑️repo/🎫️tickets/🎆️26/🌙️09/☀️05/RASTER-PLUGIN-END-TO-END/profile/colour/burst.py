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
seq=list(zip(prof['samples'],prof['timeDeltas'][1:]+[0]))
runs=[];cur=[];idle=0
for s,d in seq:
    f=byid[s]['callFrame']['functionName']
    if f=='(idle)':
        idle+=d
        if idle>20000 and cur: runs.append(cur);cur=[]
    else: idle=0;cur.append((s,d))
if cur:runs.append(cur)
runs.sort(key=lambda r:-sum(d for _,d in r))
print('busy runs',len(runs),'longest s',[round(sum(d for _,d in r)/1e6,2) for r in runs[:6]])
for r in runs[:2]:
    c=collections.Counter();tot=0
    for s,d in r:
        tot+=d;c[nm(byid[s])]+=d
    print('--- run',round(tot/1e6,2));[print('%5.1f%% %s'%(v/tot*100,k[:150])) for k,v in c.most_common(10)]
