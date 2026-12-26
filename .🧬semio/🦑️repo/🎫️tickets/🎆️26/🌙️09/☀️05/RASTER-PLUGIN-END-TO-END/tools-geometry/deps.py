import os,re,sys,tomllib
root=sys.argv[1]
ws={}
def load(p):
    with open(p,'rb') as f: return tomllib.load(f)
crates=[]
for top in ['✏️s/🔌️plugins/🖨️raster','🌎️hub','🧰️framework']:
    for d,ds,fs in os.walk(os.path.join(root,top)):
        ds[:]=[x for x in ds if x not in('node_modules','target') and not x.startswith('🗑')]
        if 'Cargo.toml' in fs:
            t=load(os.path.join(d,'Cargo.toml'))
            n=t.get('package',{}).get('name','')
            if 'raster' in n or 'plugin-app-impl' in n or 'plugin_app_impl' in n: crates.append((n,d,t))
pat=re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
seen_files=set()
def walk(f,cfg_test_skip,out):
    f=os.path.normpath(f)
    if f in out or not os.path.isfile(f): return
    out.add(f); seen_files.add(f)
    lines=open(f,encoding='utf-8').read().split('\n')
    base=os.path.dirname(f)
    stack=[]; pending=None; test=False; attrs=''
    for l in lines:
        s=l.strip()
        if s.startswith('//'): continue
        m=pat.search(s)
        if m: pending=m.group(1)
        if 'cfg(test)' in s or 'cfg(all(test' in s: test=True
        if '#[path' in s and m and s.startswith('#[') and ' mod ' not in s: continue
        mm=re.search(r'\bmod\s+(\w+)\s*([;{])',s)
        if mm:
            name,kind=mm.groups()
            cur=os.path.join(base,*[x for x in stack])
            if kind=='{':
                stack.append(pending if pending else name); 
            else:
                if not test:
                    if pending: walk(os.path.join(cur,pending),False,out)
                    else:
                        for c in (os.path.join(cur,name+'.rs'),os.path.join(cur,name,'mod.rs')): walk(c,False,out)
            pending=None; test=False
        elif s=='}' and stack and not l.startswith(' '*(4*len(stack))): stack.pop()
        elif s and not s.startswith('#'): pending=None; test=False
        for inc in re.findall(r'include!\("([^"]+)"\)',s): walk(os.path.join(base,inc),False,out)
for n,d,t in sorted(crates):
    lib=t.get('lib',{}).get('path','src/lib.rs')
    files=set(); walk(os.path.join(d,lib),True,files)
    deps=set()
    for sec in [t.get('dependencies',{})]+[x.get('dependencies',{}) for x in t.get('target',{}).values()]:
        deps|={k.replace('-','_') for k in sec}
    deps.add(t.get('lib',{}).get('name',n.replace('-','_')))
    miss={}
    for f in files:
        src=open(f,encoding='utf-8').read()
        src=re.split(r'\n#\[cfg\(test\)\]\s*\nmod \w+ \{',src)[0]
        src=re.sub(r'//[^\n]*','',src); src=re.sub(r'"(\\.|[^"\\])*"','""',src)
        alias=set(re.findall(r'extern crate \w+ as (\w+)',src))
        for c in set(re.findall(r'(?<![\w:])(semio_\w+)::',src)):
            if c not in deps and c not in alias: miss.setdefault(c,f.replace(root+'/',''))
    if miss: print(n,len(files),miss)
print(len(crates),'crates',len(seen_files),'files')
allrs=set()
for d,ds,fs in os.walk(os.path.join(root,'✏️s/🔌️plugins/🖨️raster')):
    ds[:]=[x for x in ds if not x.startswith(('🗑','🧪')) and x not in('target','📦️packages','node_modules')]
    allrs|={os.path.normpath(os.path.join(d,f)) for f in fs if f.endswith('.rs')}
for f in sorted(allrs-seen_files): print('UNMOUNTED',f.replace(root+'/',''))
