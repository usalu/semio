"""Brings Cargo.lock files in line with their manifests for packages of our own: lockfix.py <out dir> <workspace Cargo.toml>...
Rules of Cargo's lock: a member carries all its dependencies (dev and optional too); a package that is no member carries normal and build dependencies, optional ones only if they were locked before. New external packages are copied whole from a reference lock; anything unclear is reported, never guessed."""
import collections,json,os,re,subprocess,sys
B=subprocess.Popen(['/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun','-e','for await(const p of console){try{console.log(JSON.stringify(Bun.TOML.parse(await Bun.file(p).text())))}catch(e){console.log(JSON.stringify({__error:String(e)}))}}'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
L='/Users/ueli/Documents/semio/';C={}
def load(p):
    if p not in C:
        B.stdin.write((p+'\n').encode());B.stdin.flush();C[p]=json.loads(B.stdout.readline())
        if '__error' in C[p]:raise ValueError(p+' '+C[p]['__error'])
    return C[p]
nm=lambda b:re.search(r'^name = "([^"]+)"',b,re.M)[1];vr=lambda b:re.search(r'^version = "([^"]+)"',b,re.M)[1];ext=lambda b:re.search(r'^source = ',b,re.M) is not None;ds=lambda b:(lambda m:re.findall(r'^ "([^"]+)",?$',m[1],re.M) if m else [])(re.search(r'^dependencies = \[\n(.*?)^\]',b,re.M|re.S))
def blocks(p):
    s=open(p,encoding='utf8').read();h,*b=s.split('[[package]]\n');tail=''
    m=re.search(r'\n(\[(?!\[package).*)',b[-1],re.S)
    if m:tail=b[-1][m.start()+1:];b[-1]=b[-1][:m.start()+1]
    return h,[x.rstrip('\n')+'\n' for x in b],tail
def real(d):return os.path.normpath(d)
def home(d,m):
    r=m.get('package',{}).get('workspace')
    if r:return real(os.path.join(d,r))
    if 'workspace' in m:return d
    q=os.path.dirname(d)
    while len(q)>=len(L)-1:
        f=q+'/Cargo.toml'
        if os.path.isfile(f) and 'workspace' in load(f):return q
        q=os.path.dirname(q)
def table(d):
    m=load(d+'/Cargo.toml');h=home(d,m);W=load(h+'/Cargo.toml')['workspace'] if h else {};out=[]
    for scope in[m]+list(m.get('target',{}).values()):
        for k in('dependencies','build-dependencies','dev-dependencies'):
            for n,v in scope.get(k,{}).items():
                v={'version':v} if isinstance(v,str) else dict(v);b=d
                if v.get('workspace'):
                    q=W.get('dependencies',{}).get(n);q={'version':q} if isinstance(q,str) else dict(q or {});v={**q,**{x:y for x,y in v.items() if x!='workspace'}};b=h
                out.append((v.get('package',n),k=='dev-dependencies',bool(v.get('optional')),real(os.path.join(b,v['path'])) if 'path' in v else None,v.get('version')))
    ver=m['package'].get('version','0.0.0');ver=W.get('package',{}).get('version','0.0.0') if isinstance(ver,dict) else ver
    return m['package']['name'],ver,out
REF=[]
def ref(name):
    if not REF:
        for r in('Cargo.lock','🧰️framework/Cargo.lock','🌎️hub/Cargo.lock'):REF.append({(nm(b),vr(b)):b for b in blocks(L+r)[1] if ext(b)})
    return {k:b for R in REF for k,b in R.items() if k[0]==name}
def fix(w,outdir):
    base=real(os.path.dirname(L+w));W=load(L+w);head,bl,tail=blocks(base+'/Cargo.lock');old={nm(b):b for b in bl if not ext(b)};E=collections.defaultdict(list)
    for b in bl:
        if ext(b):E[nm(b)].append(b)
    mem={real(os.path.join(base,x)) for x in W['workspace'].get('members',[])}|({base} if 'package' in W else set());problems=[];new={};todo=sorted(mem);seen={};added=[]
    while todo:
        d=todo.pop()
        if d in seen:continue
        if not os.path.isfile(d+'/Cargo.toml'):problems.append('missing '+os.path.relpath(d,L));continue
        n,v,deps=table(d);seen[d]=n;was={x.split(' ')[0]:x for x in ds(old[n])} if n in old else {};want={}
        for name,dev,opt,path,req in deps:
            if d not in mem and(dev or opt and name not in was):continue
            want[name]=path
            if path:todo.append(path)
            elif name not in E:
                c=ref(name)
                if len(c)!=1:problems.append(f'external {name} for {n}: {sorted(k[1] for k in c)}');continue
                add=[*c.values()]
                while add:
                    b=add.pop();E[nm(b)].append(b);added.append((nm(b),vr(b)))
                    for x in ds(b):
                        q=x.split(' ')[0]
                        if q not in E:
                            z={k:y for k,y in ref(q).items() if len(x.split(' '))<2 or k[1]==x.split(' ')[1]}
                            if len(z)==1:add+=z.values()
                            else:problems.append(f'external {q} below {nm(b)}: {sorted(k[1] for k in z)}')
        row=[]
        for name in want:
            if name in was:row.append(was[name])
            elif want[name] is None and len(E.get(name,[]))>1:problems.append(f'{n} needs {name}, several versions locked: {[vr(b) for b in E[name]]}');row.append(name)
            else:row.append(name)
        b=f'name = "{n}"\nversion = "{v}"\n'+('dependencies = [\n'+''.join(f' "{x}",\n' for x in sorted(row))+']\n' if row else '')
        if n in new and new[n]!=b:problems.append('two packages named '+n)
        new[n]=b
    use=collections.deque(x for b in new.values() for x in ds(b));live=set()
    while use:
        x=use.popleft();p=x.split(' ')
        for b in E.get(p[0],[]):
            k=(p[0],vr(b))
            if k in live or len(p)>1 and p[1]!=vr(b):continue
            live.add(k);use.extend(ds(b))
    gone=[(nm(b),vr(b)) for v in E.values() for b in v if (nm(b),vr(b)) not in live]
    rows=[*new.values()]+[b for v in E.values() for b in v if (nm(b),vr(b)) in live]
    key=lambda b:(nm(b),[(0,int(t),'') if t.isdigit() else (1,0,t) for t in re.split(r'[.+-]',vr(b))])
    text=head+'\n'.join('[[package]]\n'+b for b in sorted(rows,key=key))+('\n'+tail if tail else '');before=open(base+'/Cargo.lock',encoding='utf8').read()
    r={'w':w,'changed':text!=before,'ownAdded':sorted(set(new)-set(old)),'ownGone':sorted(set(old)-set(new)),'extAdded':added,'extGone':gone,'edges':sum(old[n]!=new[n] for n in new if n in old),'problems':problems}
    if text!=before:
        o=outdir+'/'+os.path.dirname(w)+'/Cargo.lock';os.makedirs(os.path.dirname(o),exist_ok=True);open(o,'w',encoding='utf8').write(text)
    return r
res=[]
for w in sys.argv[2:] if sys.argv[2]!='--all' else open('/private/tmp/claude-501/s/790779856170/scratchpad/lock/all-ws.txt').read().split('\n'):
    if not w:continue
    try:res.append(fix(w,sys.argv[1]))
    except Exception as e:res.append({'w':w,'changed':None,'problems':['ERROR '+repr(e)[:160]]})
json.dump(res,open(sys.argv[1]+'/result.json','w'),ensure_ascii=False,indent=0);B.stdin.close()
for r in res[:12]:print(r['w'][-62:],'changed',r['changed'],'own +',len(r.get('ownAdded',[])),'-',len(r.get('ownGone',[])),'ext +',r.get('extAdded'),'-',r.get('extGone'),'edges',r.get('edges'),'problems',r['problems'][:3])
