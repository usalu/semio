"""🔎️ Checks the staged crates without a compiler: dependency paths, names and features, `#[path]` targets, single mounts, dependency cycles and undeclared extern names."""
import collections,os,pathlib,re,sys
from pip._vendor import tomli as tomllib
root=pathlib.Path(sys.argv[1]);tree=pathlib.Path(sys.argv[2]);errors=[]
def at(p):
    p=pathlib.Path(os.path.normpath(p));s=tree/p.relative_to(root);return s if s.exists() else p
load=lambda p:tomllib.loads(at(p).read_text())
rootm=load(root/'Cargo.toml');members=[root/m/'Cargo.toml' for m in rootm['workspace']['members'] if '*' not in m]
workspaces={}
def owner(path,m):
    if 'workspace' in m.get('package',{}):folder=pathlib.Path(os.path.normpath(path.parent/m['package']['workspace']))
    else:folder=next(q for q in path.parents if at(q/'Cargo.toml').exists() and '[workspace]' in at(q/'Cargo.toml').read_text())
    if folder not in workspaces:workspaces[folder]=load(folder/'Cargo.toml')['workspace'].get('dependencies',{})
    return folder,workspaces[folder]
def tables(m):
    for k in('dependencies','dev-dependencies','build-dependencies'):yield k,m.get(k,{})
    for t in m.get('target',{}).values():
        for k in('dependencies','dev-dependencies'):yield k,t.get(k,{})
def deps(path,m):
    for kind,table in tables(m):
        for alias,d in table.items():
            d={'version':d} if isinstance(d,str) else d;base=path.parent
            if d.get('workspace'):
                folder,shared=owner(path,m);w=shared.get(alias)
                if w is None:errors.append(f'{path}: no workspace dependency {alias}');continue
                w={'version':w} if isinstance(w,str) else w;d={**w,**{k:v for k,v in d.items() if k!='workspace'},'features':w.get('features',[])+d.get('features',[])};base=folder
            yield kind,alias,d,(pathlib.Path(os.path.normpath(base/d['path']))/'Cargo.toml' if 'path' in d else None)
only=sys.argv[3:]
changed=[root/o for o in only] or [root/p.relative_to(tree) for p in tree.rglob('Cargo.toml') if p.relative_to(tree).parts[0]!='Cargo.toml' and '[package]' in p.read_text()]
manifests={};graph=collections.defaultdict(set);todo=[*members]
while todo:
    p=todo.pop()
    if p in manifests:continue
    if not at(p).exists():errors.append(f'missing manifest {p}');continue
    manifests[p]=m=load(p)
    for kind,alias,d,t in deps(p,m):
        if t is None:continue
        if kind!='dev-dependencies':graph[p].add(t)
        todo.append(t)
name=lambda p:manifests[p]['package']['name']
state={}
def visit(p):
    stack=[(p,iter(graph[p]))];state[p]=1
    while stack:
        q,it=stack[-1]
        for n in it:
            if state.get(n)==1:errors.append('cycle '+' > '.join(name(x) for x,_ in stack[[x for x,_ in stack].index(n):]));continue
            if n not in state and n in manifests:state[n]=1;stack.append((n,iter(graph[n])));break
        else:state[q]=2;stack.pop()
for p in list(manifests):
    if p not in state:visit(p)
STD={'std','core','alloc','crate','self','super','Self'}
def feature(dep,f):return f=='default' or f in dep.get('features',{}) or any(a==f and d.get('optional') for _,t in tables(dep) for a,d in t.items() if isinstance(d,dict))
mounts=collections.defaultdict(list)
for p in changed:
    m=manifests.get(p)
    if m is None:errors.append(f'{p} is not reachable from the workspace');continue
    declared={};paths={}
    for kind,alias,d,t in deps(p,m):
        target=manifests.get(t) if t else None
        if t and target is None:errors.append(f'{name(p)}: {alias} -> missing {t}');continue
        if target:
            want=d.get('package',alias)
            if target['package']['name']!=want:errors.append(f"{name(p)}: {alias} is {target['package']['name']}")
            for f in d.get('features',[]):
                if not feature(target,f):errors.append(f'{name(p)}: {alias} has no feature {f}')
        lib=(target or {}).get('lib',{}).get('name') if 'package' not in d else None
        declared[(lib or alias).replace('-','_')]=(alias,kind);paths[alias]=target
    for f,items in m.get('features',{}).items():
        for i in items:
            dep,_,sub=i.partition('/')
            if i.startswith('dep:'):
                if i[4:] not in paths:errors.append(f'{name(p)}: feature {f} names unknown {i}')
            elif sub:
                if dep.rstrip('?') not in paths:errors.append(f'{name(p)}: feature {f} names unknown {i}')
                elif paths[dep.rstrip('?')] and not feature(paths[dep.rstrip('?')],sub):errors.append(f'{name(p)}: {i} does not exist')
            elif i not in m['features']:errors.append(f'{name(p)}: feature {i} missing')
    used=set();seen=set();queue=[(pathlib.Path(os.path.normpath(p.parent/m['lib']['path'])),True)]
    while queue:
        f,rootfile=queue.pop();mounts[f].append(name(p))
        if f in seen:errors.append(f'{name(p)} mounts twice {f}');continue
        seen.add(f);text=at(f).read_text();code=re.sub(r'//.*','',re.sub(r'"(?:\\.|[^"\\])*"',lambda x:x[0] if '.rs' in x[0] else '""',text))
        used|={w for w in re.findall(r'(?<![:\w.])([a-z_][a-z0-9_]*)::',code)}|set(re.findall(r'extern crate (\w+)',code))
        for x in re.finditer(r'#\[path = "([^"]+)"\]',code):
            inline=[]
            t=pathlib.Path(os.path.normpath(f.parent/x[1]))
            if at(t).exists():queue.append((t,False))
            else:errors.append(f"{name(p)}: {f.parent.name}/{f.name} mounts missing {x[1]}")
    aliases=set(re.findall(r'extern crate \w+ as (\w+)',''.join(at(f).read_text() for f in seen)))|set(re.findall(r'use [\w:]+ as (\w+)',''.join(at(f).read_text() for f in seen)))
    crates=re.compile('semio_|infinite|ui_|neural|protocol|serde|resvg|tiny')
    for w in sorted(used-aliases-STD):
        if crates.match(w) and w not in declared:print(f'  check {name(p)}: uses `{w}::` with no dependency of that name')
    unused=[a for n,(a,_) in declared.items() if n not in used]
    print(f"{name(p)}: {len(seen)} files, deps never named in source: {unused or '-'}")
for f,who in mounts.items():
    if len(who)>1:errors.append(f'{f} mounted by {who}')
print(f'{len(manifests)} manifests',f'{len(errors)} errors',*dict.fromkeys(str(e).replace(str(root)+'/','') for e in errors),sep='\n')
