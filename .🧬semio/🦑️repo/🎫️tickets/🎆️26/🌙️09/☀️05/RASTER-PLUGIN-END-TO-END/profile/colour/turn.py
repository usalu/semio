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
memo={}
def inpoll(s):
    if s not in memo:
        c=s;r=False
        while c is not None:
            if '[async-lift]' in nm(byid[c]) or '#3794 ' in nm(byid[c]): r=True;break
            c=par.get(c)
        memo[s]=r
    return memo[s]
runs=[];cur=[];gap=0;at=0
for s,d in zip(prof['samples'],prof['timeDeltas'][1:]+[0]):
    if inpoll(s): cur.append((s,d,at));gap=0
    else:
        gap+=d
        if gap>4000 and cur: runs.append(cur);cur=[]
    at+=d
if cur:runs.append(cur)
L=lambda r:sum(d for _,d,_ in r)
runs.sort(key=lambda r:-L(r))
print('turns',len(runs),'longest s',[round(L(r)/1e6,2) for r in runs[:6]],'median ms',round(L(runs[len(runs)//2])/1e3,1))
r=runs[0];inc=collections.Counter();selfn=collections.Counter()
for s,d,_ in r:
    selfn[nm(byid[s])]+=d;seen=set();c=s
    while c is not None:seen.add(nm(byid[c]));c=par.get(c)
    for k in seen:inc[k]+=d
print('start s',round(r[0][2]/1e6,1));print('self');[print('%5.1f%% %s'%(v/L(r)*100,k[:150])) for k,v in selfn.most_common(12)]
print('deepest frames over 60%');[print('%5.1f%% %s'%(v/L(r)*100,k[:170])) for k,v in inc.most_common(70) if 0.25<v/L(r)<0.999]
