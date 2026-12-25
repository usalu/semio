import os,re,glob,json,tomllib,sys
os.chdir(os.path.expanduser(sys.argv[1]))
BIM='✏️s/🔌️plugins/🏙️bim'; M=BIM+'/🗿️artifacts/🏢️model'
def load(p): return tomllib.load(open(p,'rb'))
mans={}
for d,ds,ns in os.walk(BIM):
    ds[:]=[x for x in ds if x not in('node_modules','target','🗑️generated')]
    if 'Cargo.toml' in ns:
        t=load(d+'/Cargo.toml')
        if 'package' in t: mans[os.path.normpath(d)]=t
names={}
for d,t in mans.items():
    names.setdefault(t['package']['name'],[]).append(d)
print('bim packages',len(mans),'duplicate names',[k for k,v in names.items() if len(v)>1])
def members(w):
    ws=load(w+'/Cargo.toml')['workspace']
    out=set()
    for m in ws.get('members',[]):
        g=glob.glob(os.path.join(glob.escape(w),m))
        if not g: print('member missing on disk',w,m)
        out|={os.path.normpath(p) for p in g}
    return ws,out
wss={w:members(w) for w in (M,BIM+'/🏭️bridge')}
root,rm=members('.')
ex={os.path.normpath(x) for x in root.get('exclude',[])}
for d,t in mans.items():
    w=[k for k,(ws,mm) in wss.items() if d in mm]
    if not w and d not in rm: print('NOT A MEMBER',d)
# deps
def tables(t):
    for scope in [t]+list(t.get('target',{}).values()):
        for k in ('dependencies','build-dependencies','dev-dependencies'):
            yield k,scope.get(k,{})
def wsof(d,t):
    w=t['package'].get('workspace')
    if w: return load(os.path.join(d,w,'Cargo.toml'))['workspace'], os.path.normpath(os.path.join(d,w))
    c=d
    while c:
        f=os.path.join(c,'Cargo.toml')
        if os.path.isfile(f) and 'workspace' in load(f): return load(f)['workspace'],c
        c=os.path.dirname(c)
    return root,'.'
graph={}
for d,t in mans.items():
    ws,wd=wsof(d,t); deps={}
    for kind,tab in tables(t):
        for key,v in tab.items():
            v=v if isinstance(v,dict) else {'version':v}
            base=d
            if v.get('workspace'):
                wv=ws.get('dependencies',{}).get(key)
                if wv is None: print('UNDECLARED workspace dep',d[len(M):],key); continue
                v={**(wv if isinstance(wv,dict) else {'version':wv}),**{k:x for k,x in v.items() if k!='workspace'}}; base=wd
            real=v.get('package',key)
            if 'path' in v:
                p=os.path.normpath(os.path.join(base,v['path']))
                if not os.path.isfile(p+'/Cargo.toml'): print('BAD PATH',d[len(M):],key,p); continue
                pt=load(p+'/Cargo.toml')['package']['name']
                if pt!=real: print('WRONG PACKAGE',d,key,pt)
                if p in mans: deps.setdefault(kind,set()).add((key,p,bool(v.get('optional'))))
    graph[d]=deps
    feats=t.get('features',{})
    dk={k for kind,tab in tables(t) for k in tab}
    for f,l in feats.items():
        for x in l:
            m=re.match(r'(?:dep:)?([^/?]+)\??(/(.+))?$',x)
            n,sub=m[1],m[3]
            if sub or x.startswith('dep:'):
                if n not in dk: print('FEATURE names absent dep',d[len(M):],f,x); continue
                if sub:
                    for kind,tab in tables(t):
                        if n in tab:
                            for kk,pp,_ in graph[d].get(kind,()):
                                if kk==n and sub not in mans[pp].get('features',{}): print('FEATURE missing in target',d[len(M):],f,x)
            elif n not in feats and n not in dk: print('FEATURE unknown',d[len(M):],f,x)
# cycles
def cyc(kinds,label):
    color={}; stack=[]; found=[]
    sys.setrecursionlimit(5000)
    def go(n):
        color[n]=1; stack.append(n)
        for k in kinds:
            for _,p,_o in graph[n].get(k,()):
                if color.get(p)==1: found.append([mans[x]['package']['name'] for x in stack[stack.index(p):]])
                elif p not in color: go(p)
        stack.pop(); color[n]=2
    for n in graph:
        if n not in color: go(n)
    print(label,'cycles',len(found),found[:4])
cyc(('dependencies','build-dependencies'),'normal')
# testkit forwarding
for d,t in mans.items():
    if 'testkit' not in t.get('features',{}): continue
    have=set(t['features']['testkit'])
    for k,p,o in graph[d].get('dependencies',()):
        if 'testkit' in mans[p].get('features',{}) and not any(x in (k+'/testkit',k+'?/testkit') for x in have): print('testkit not forwarded',d.split('✳️any')[-1][:80],'->',mans[p]['package']['name'].replace('semio-s-artifact-bim-model-',''))
bo=json.load(open('📋️build-owners.json'))
def walk(o):
    if isinstance(o,dict):
        if 'name' in o and 'manifest' in o: yield o
        for v in o.values(): yield from walk(v)
    elif isinstance(o,list):
        for v in o: yield from walk(v)
own={os.path.normpath(e['root']):e for e in walk(bo) if 'bim' in e.get('manifest','')}
for d,t in mans.items():
    if d not in own: print('NOT IN build-owners',t['package']['name'],d[-90:])
    elif own[d]['name']!=t['package']['name']: print('owner name mismatch',d)
for d in own:
    if d not in mans: print('owner without manifest',d)
