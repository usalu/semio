import os,re,sys,glob
from pip._vendor import tomli as tomllib
ROOT='/Users/ueli/Documents/semio'
def strip(s):
    s=re.sub(r'//[^\n]*','',s)
    return re.sub(r'"(?:\\.|[^"\\])*"','""',s)
def mounts(lib):
    seen={};todo=[(lib,True,(),False)]
    while todo:
        f,isroot,path,test=todo.pop()
        if f in seen or not os.path.exists(f): 
            if not os.path.exists(f): print('  MISSING mount',f)
            continue
        seen[f]=(path,test)
        src=open(f,encoding='utf-8').read(); base=os.path.dirname(f)
        for m in re.finditer(r'((?:^[ \t]*#\[[^\n]*\]\s*)*)^[ \t]*(?:pub(?:\([a-z]+\))?\s+)?mod\s+(\w+)\s*;',src,re.M):
            a=m.group(1); n=m.group(2)
            p=re.search(r'path\s*=\s*"([^"]+)"',a)
            t=test or bool(re.search(r'cfg\(\s*test',a))
            if p: cand=os.path.normpath(os.path.join(base,p.group(1)))
            else:
                cand=os.path.join(base,n+'.rs') 
                if not os.path.exists(cand): cand=os.path.join(base,n,'mod.rs')
            todo.append((cand,False,path+(n,),t))
    return seen
ws={}
def wsdeps(d):
    while d.startswith(ROOT):
        p=os.path.join(d,'Cargo.toml')
        if os.path.exists(p):
            t=tomllib.loads(open(p,encoding='utf-8').read())
            if 'workspace' in t: return t['workspace'].get('dependencies',{}),d
        d=os.path.dirname(d)
    return {},None
manifests={}
for p in glob.glob(ROOT+'/**/📦️packages/🦀️rust/Cargo.toml',recursive=True):
    try: t=tomllib.loads(open(p,encoding='utf-8').read())
    except Exception as e: continue
    if 'package' in t: manifests[p]=t
libname={}
for p,t in manifests.items():
    libname[t['package']['name']]=t.get('lib',{}).get('name',t['package']['name']).replace('-','_')
touched=set()
for l in open(glob.glob(ROOT+'/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/🗑️generated/apply-backup-applied-*.files')[0],encoding='utf-8'):
    touched.add(os.path.join(ROOT,l.strip()))
result={}
for p,t in manifests.items():
    d=os.path.dirname(p)
    lib=os.path.normpath(os.path.join(d,t.get('lib',{}).get('path','src/lib.rs')))
    if not os.path.exists(lib): continue
    import io,contextlib
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf): m=mounts(lib)
    hit=[f for f in m if f in touched]
    if hit or p in touched: result[p]=(t,m,hit)
print(len(result),'crates touched')
import pickle
pickle.dump((result,libname,manifests),open('/private/tmp/claude-501/s/570836594161/scratchpad/crates.pkl','wb'))
allnames=set(libname.values())|{'neural_engine','flow','flow_extension_sdk','protocol','serde','serde_json','parry3d','dsl','store','schema','pack','plugin','vector'}
for p,(t,m,hit) in sorted(result.items()):
    deps={}
    ws_d,_=wsdeps(os.path.dirname(p))
    normal=set(); dev=set()
    def add(tab,into):
        for k,v in tab.items():
            key=k.replace('-','_')
            if isinstance(v,dict) and v.get('workspace'): v=ws_d.get(k,v)
            pkg=v.get('package',k) if isinstance(v,dict) else k
            renamed=isinstance(v,dict) and 'package' in v
            into.add(key if renamed else libname.get(pkg,key))
    add(t.get('dependencies',{}),normal); add(t.get('dev-dependencies',{}),dev); add(t.get('build-dependencies',{}),dev)
    for target in t.get('target',{}).values(): add(target.get('dependencies',{}),normal)
    self={libname[t['package']['name']]}
    for f,(path,test) in m.items():
        src=strip(open(f,encoding='utf-8').read())
        # drop inline cfg(test) modules tail
        cut=re.search(r'#\[cfg\(test\)\]\s*(#\[[^\n]*\]\s*)*mod \w+\s*\{',src)
        body=src[:cut.start()] if cut else src
        local=set(re.findall(r'\bmod\s+(\w+)',src))|set(re.findall(r'\bas\s+(\w+)\s*[;,}]',src))
        for mm in re.finditer(r'(?<![:\w.$])(?:::)?([a-z_][a-z0-9_]*)::',body):
            n=mm.group(1)
            if n in allnames and n not in normal and n not in self and n not in local and not (test and n in dev):
                if re.search(r'(extern crate [^;]*\b%s\b|use [^;]*::%s[;,}: ])'%(n,n),src): continue
                print(t['package']['name'],'|',n,'|',f.replace(ROOT+'/',''),body[:mm.start()].count('\n')+1,'(test)' if test else '')
