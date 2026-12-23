import sys,os,re,json,collections
C='/Users/ueli/Documents/semio/';O='/Users/ueli/.l/3f08/warm-0/'
def rel(l):
    for m in ('warm-0/','documents/semio/','Documents/semio/'):
        i=l.find(m)
        if i>=0:return l[i+len(m):]
    return l
ls=[l for l in open(sys.argv[1]).read().split('\n') if l]
cfg=json.load(open(sys.argv[2]))
allf={rel(l) for l in ls}
mine={p for p in allf if 'node_modules' not in p}
lower={p.lower():p for p in mine}
pkgs={}
for p in mine:pass
def find_pkg(name,d):
    while True:
        q=os.path.join(C,d,'node_modules',name)
        if os.path.exists(q):return os.path.realpath(q)
        if not d:return None
        d=os.path.dirname(d)
def exp(v,star):
    if isinstance(v,str):return v.replace('*',star)
    if isinstance(v,dict):
        for k in ('types','bun','import','node','default'):
            if k in v:
                r=exp(v[k],star)
                if r:return r
    if isinstance(v,list):return exp(v[0],star)
def resolve(spec,f):
    if spec.startswith('.'):
        t=os.path.normpath(os.path.join(os.path.dirname(f),spec))
    else:
        parts=spec.split('/');n=2 if spec.startswith('@') else 1
        r=find_pkg('/'.join(parts[:n]),os.path.dirname(f))
        if not r or '/node_modules' in r or not r.startswith(C):return None
        sub='.'+''.join('/'+x for x in parts[n:])
        pj=json.load(open(r+'/package.json'));e=pj.get('exports')
        t=None
        if isinstance(e,str):e={'.':e}
        if e:
            if sub in e:t=exp(e[sub],'')
            else:
                for k,v in e.items():
                    if '*' in k:
                        a,b=k.split('*')
                        if sub.startswith(a) and sub.endswith(b):t=exp(v,sub[len(a):len(sub)-len(b)]);break
        elif sub=='.':t=pj.get('types') or pj.get('module') or pj.get('main')
        else:t=sub
        if not t:return None
        t=os.path.relpath(os.path.normpath(os.path.join(r,t)),C)
    for c in (t,t+'.ts',t+'.tsx',t+'.d.ts',t+'.mts',t+'/index.ts',re.sub(r'\.m?js$','.ts',t),re.sub(r'\.mjs$','.d.mts',t),re.sub(r'\.mjs$','.mts',t)):
        if c in mine:return c
pat=re.compile(r'''(?:\bfrom|\bimport|\bimport\s*\(|\brequire\s*\()\s*\(?\s*["'`]([^"'`\n$]+)["'`]''')
def text(f):
    for b in (O,C):
        try:return open(b+f,errors='replace').read()
        except OSError:pass
    return ''
g={f:set() for f in mine};dyn=collections.defaultdict(set)
for f in mine:
    if f.endswith('.json'):continue
    s=text(f)
    for m in pat.finditer(s):
        t=resolve(m.group(1),f)
        if t and t!=f:g[f].add(t)
roots=[rel(x) for x in cfg['files']]
def reach(cut=None,rs=roots):
    seen=set();st=[r for r in rs if r in g and r!=cut]
    seen.update(st)
    while st:
        x=st.pop()
        for y in g[x]:
            if y!=cut and y not in seen:seen.add(y);st.append(y)
    return seen
full=reach()
size=lambda s:sum(os.path.getsize(O+p) if os.path.exists(O+p) else os.path.getsize(C+p) for p in s)/1e6
print('unique repo files',len(mine),'MB',round(size(mine),1),'reached by my graph',len(full))
e=collections.Counter();b=collections.Counter()
for p in mine:x=os.path.splitext(p)[1];e[x]+=1;b[x]+=size([p])
print({k:(e[k],round(b[k],1)) for k in e})
roots_in=[r for r in roots]
print('--per root closure (exclusive)')
rows=[]
for r in roots:
    c=reach(rs=[r]);o=reach(rs=[x for x in roots if x!=r])
    rows.append((len(full-o),len(c),r.split('📚️library/')[-1]))
for x in sorted(rows,reverse=True)[:8]:print(x)
print('--gateways: files lost when one file is removed')
d=[]
for f in full:
    if len(g[f])==0:continue
    lost=full-reach(cut=f);d.append((len(lost),round(size(lost),1),f))
for x in sorted(d,reverse=True)[:14]:print(x)
sys.setrecursionlimit(100000)
idx={};low={};stack=[];on=set();sccs=[]
def sc(v):
    idx[v]=low[v]=len(idx);stack.append(v);on.add(v)
    for w in g[v]:
        if w not in idx:sc(w);low[v]=min(low[v],low[w])
        elif w in on:low[v]=min(low[v],idx[w])
    if low[v]==idx[v]:
        c=[]
        while True:
            w=stack.pop();on.discard(w);c.append(w)
            if w==v:break
        sccs.append(c)
for f in mine:
    if f not in idx:sc(f)
big=sorted(sccs,key=len,reverse=True)
print('--scc',[(len(c),round(size(c),1)) for c in big[:5]])
S=set(big[0])
cl=sorted((len(reach(rs=[r])),r.split('📚️library/')[-1]) for r in roots)
print('smallest root closures',cl[:6])
for t in ['🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts']:
    print('hub in',t in full, [f.split('📚️library/')[-1] for f in mine if t in g[f]][:6])
print('hub files',sum(p.startswith('🌎️hub') for p in full),'hub closure',len(reach(rs=['🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts'])))
print('=== chain')
r0=[r for r in roots if r.endswith('📏️short/🟦️.ts')][0]
def path(a,pred):
    par={a:None};q=collections.deque([a])
    while q:
        x=q.popleft()
        if pred(x):
            out=[]
            while x:out.append(x);x=par[x]
            return out[::-1]
        for y in sorted(g[x]):
            if y not in par:par[y]=x;q.append(y)
short=lambda p:p.replace('🧰️framework/','').replace('🛍️products/🦑️repo/🔨️modules/📚️library/','L/')
for tgt in sorted(S,key=lambda f:0)[:0]:pass
print([short(x) for x in path(r0,lambda x:x in S)])
print('direct',[short(x) for x in g[r0]])
rows=[]
allr=reach(rs=[r0])
for f in allr:
    if f==r0:continue
    n=len(allr-reach(cut=f,rs=[r0]));rows.append((n,short(f)))
for x in sorted(rows,reverse=True)[:12]:print(x)
