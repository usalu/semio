import os,re,sys,time,glob
from pip._vendor import tomli
R='/Users/ueli/Documents/semio'
def load(p): return tomli.loads(open(p,encoding='utf-8').read())
def workspace_of(p):
    d=os.path.dirname(p)
    own=load(p).get('package',{}).get('workspace')
    if own: d=os.path.normpath(os.path.join(d,own));return d,load(d+'/Cargo.toml')['workspace']
    while d.startswith(R):
        c=d+'/Cargo.toml'
        if os.path.isfile(c) and 'workspace' in (w:=load(c)): return d,w['workspace']
        d=os.path.dirname(d)
    return R,load(R+'/Cargo.toml')['workspace']
def missing():
    out=[];root=load(R+'/Cargo.toml');ws=root['workspace'];wsdeps=ws.get('dependencies',{})
    for wd,w in [(R,ws),(R+'/🧰️framework',load(R+'/🧰️framework/Cargo.toml')['workspace'])]:
        for m in w.get('members',[]):
            for h in (glob.glob(os.path.join(wd,m)) if '*' in m else [os.path.join(wd,m)]):
                if not os.path.isfile(h+'/Cargo.toml'): out.append(('workspace member',m))
    seen={};todo=[R+'/🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml'];files=[]
    while todo:
        p=os.path.normpath(todo.pop())
        if p in seen: continue
        if not os.path.isfile(p): out.append(('manifest',p)); seen[p]=None; continue
        d=seen[p]=load(p);base=os.path.dirname(p)
        for t in [d.get('dependencies',{}),d.get('build-dependencies',{})]+[x.get('dependencies',{}) for x in d.get('target',{}).values()]:
            for n,v in t.items():
                if isinstance(v,dict):
                    if 'path' in v: todo.append(os.path.join(base,v['path'],'Cargo.toml'))
                    elif v.get('workspace'):
                        wd,own=workspace_of(p);w=own.get('dependencies',{}).get(n)
                        if w is None: out.append(('workspace dependency',n,p.replace(R+'/',''),wd.replace(R,'.')))
                        elif isinstance(w,dict) and 'path' in w: todo.append(os.path.join(wd,w['path'],'Cargo.toml'))
        for t in [d.get('lib',{})]+d.get('bin',[]):
            if 'path' in t: files.append((os.path.normpath(os.path.join(base,t['path'])),True,p))
        for f in ['src/lib.rs','src/main.rs','build.rs']:
            if os.path.isfile(os.path.join(base,f)): files.append((os.path.join(base,f),True,p))
        if isinstance(d.get('package',{}).get('build'),str): files.append((os.path.normpath(os.path.join(base,d['package']['build'])),True,p))
    done=set()
    while files:
        f,isroot,by=files.pop()
        if f in done: continue
        done.add(f)
        if not os.path.isfile(f): out.append((by.replace(R+'/',''),f.replace(R+'/',''))); continue
        if not f.endswith('.rs'): continue
        s=open(f,errors='replace').read();base=os.path.dirname(f)
        s=re.sub(r'/\*.*?\*/','',s,flags=re.S);s=re.sub(r'^\s*//.*$','',s,flags=re.M)
        s=re.split(r'#\[cfg\((?:all\()?test\b[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*mod\s+\w+\s*\{',s)[0]
        s=re.sub(r'#\[cfg\((?:all\()?test\b[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:mod\s+\w+\s*;|use\s[^;]*;)','',s)
        for x in re.findall(r'(?<![\w"])include(?:_str|_bytes)?!\(\s*"([^"]+)"\s*\)',s):
            if 'test' not in x.lower() and '🧪' not in x and '🧫' not in x: files.append((os.path.normpath(os.path.join(base,x)),False,f))
        paths=re.findall(r'#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;',s)
        mods=base if (isroot or f.endswith(('mod.rs','/🦀️.rs'))) else f[:-3]
        for x,n in paths: files.append((os.path.normpath(os.path.join(base,x)),False,f))
        declared={n for x,n in paths}
        for n in re.findall(r'^(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;',s,re.M):
            if n in declared: continue
            c=[os.path.join(mods,n+'.rs'),os.path.join(mods,n,'mod.rs')]
            found=[x for x in c if os.path.isfile(x)]
            files.append((found[0] if found else c[0],False,f))
    return out,len(seen),len(done)
if len(sys.argv)>1:
    end=time.time()+4*3600
    while time.time()<end:
        if not missing()[0]:
            time.sleep(60)
            if not missing()[0]: print('complete at',time.strftime('%H:%M'));break
        else: time.sleep(30)
    else: print('still incomplete',missing()[0][:5])
else:
    m,c,n=missing();print(c,'crates',n,'files',len(m),'gaps')
    for x in m[:15]: print(x)
