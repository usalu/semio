import json,sys,re,glob,collections
names={}
prof=json.load(open(sorted(glob.glob(sys.argv[1]))[int(sys.argv[2])]))
need=set()
for n in prof['nodes']:
    m=re.match(r'wasm-function\[(\d+)\]',n['callFrame']['functionName'])
    if m:need.add(int(m[1]))
for l in open('/private/tmp/p6/diagnose-x/named/function-names-7d561a24.txt',encoding='utf-8',errors='replace'):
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
tot=sum(tm.values());selfn=collections.Counter();inc=collections.Counter()
for s,d in tm.items():
    selfn[nm(byid[s])]+=d;seen=set();c=s
    while c is not None:seen.add(nm(byid[c]));c=par.get(c)
    for k in seen:inc[k]+=d
print('=== self');[print('%5.1f%% %s'%(v/tot*100,k)) for k,v in selfn.most_common(40)]
print('=== inclusive');[print('%5.1f%% %s'%(v/tot*100,k)) for k,v in inc.most_common(75)]
