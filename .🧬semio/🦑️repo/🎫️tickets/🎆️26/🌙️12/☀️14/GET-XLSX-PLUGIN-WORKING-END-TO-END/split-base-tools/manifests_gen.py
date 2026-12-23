"""Writes the manifests of the new crates into ../tree and the dependency lines of the existing ones."""
import os,re,sys,glob,json,tomllib,collections
W=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,W)
OUT_=os.environ.get('SPLIT_OUT','/private/tmp/claude-501/s/738254330466/scratchpad/split-base')
src_=open(W+'/verify.py',encoding='utf-8').read()
exec(src_.split("new_crates,new_mods=build(True)")[0])
crates,mods=build(True)
exec(compile(open(W+'/split.py',encoding='utf-8').read().split("def cname(k)")[0].split('CRATES={')[1].join(['CRATES={','']),'crates','exec')) if False else None
text=open(W+'/split.py',encoding='utf-8').read()
CRATES=eval(text[text.index('CRATES={')+7:text.index('def cname(k)')])
KEY={v[0].replace('-','_'):k for k,v in CRATES.items()}
NAME={k:'semio-s-artifact-stdio-xlsx-base-'+v[0] for k,v in CRATES.items()}

def manifest_paths():
    seen={}
    for base in (ROOT,I):
        for p in glob.glob(base+'/'+X+'/**/Cargo.toml',recursive=True):
            seen[os.path.relpath(p,base)]=path_of(os.path.relpath(p,base),False)
    return seen
MAN=manifest_paths()
SPEC={}   # dep name -> {'workspace':True} | {'path':repo-relative} | {'version':..}
WS=tomllib.load(open(path_of(X+'/Cargo.toml',False),'rb'))['workspace']['dependencies']
extra={}
for rel,abs_ in sorted(MAN.items()):
    doc=tomllib.load(open(abs_,'rb'))
    for table in ('dependencies','dev-dependencies'):
        for k,v in doc.get(table,{}).items():
            v={'version':v} if isinstance(v,str) else dict(v)
            v.pop('features',None); v.pop('default-features',None)
            if 'path' in v: v={'path':os.path.normpath(os.path.join(os.path.dirname(rel),v['path']))}
            elif v.get('workspace'): v={'workspace':True}
            SPEC.setdefault(k,v)
            if k not in WS and v=={'workspace':True}: pass
for k in WS: SPEC[k]={'workspace':True}

def pkg_dir(k): return E+'/'+CRATES[k][1]+'/📦️packages/🦀️rust'
for k in CRATES: SPEC[NAME[k]]={'path':pkg_dir(k)}

def line(dep,home,features=()):
    v=SPEC[dep]; parts=[]
    if v.get('workspace'): parts.append('workspace = true')
    elif 'path' in v: parts.append('path = "%s"'%os.path.relpath(v['path'],home))
    else: parts.append('version = "%s"'%v['version'])
    if features: parts.append('features = [%s]'%', '.join('"%s"'%f for f in features))
    return '%s = { %s }'%(dep,', '.join(parts))

def idents(text):
    m=mask(text); out=set()
    for n in re.findall(r'\b(semio_[a-z0-9_]+)\b',m): out.add(n.replace('_','-'))
    for n,d in [('serde_json','serde_json'),('calamine','calamine'),('quick_xml','quick-xml')]:
        if re.search(r'\b%s\b'%n,m): out.add(d)
    if re.search(r'(?<![A-Za-z0-9_:])(?:::)?zip::(?=[A-Z_a-z])',m) and re.search(r'(?<![A-Za-z0-9_:])zip::(ZipArchive|ZipWriter|write|result)',m): out.add('zip')
    for alias,dep in [('protocol','semio-os-kernel'),('store','semio-os-kernel'),('value_derive','semio-framework-value-derive'),('pack','semio-framework-pack')]:
        if re.search(r'(?<![A-Za-z0-9_.])%s::'%alias,m): out.add(dep)
    # `pack` is the library name of semio-framework-pack; both macros name `pack::snapshot::…`
    if 'transient_root!' in m or 'window_transient_owners!' in m: out|={'semio-os-kernel','semio-plugin','semio-framework-pack'}
    return out

files=collections.defaultdict(lambda:(set(),set()))
for mod in mods:
    crate=mod.chain()[0].name
    lib,test=files[crate]
    (test if mod.test else lib).add(mod.file)

def texts(fs): return '\n'.join(read(f,True) for f in sorted(fs))

EXTERN={'protocol':'extern crate semio_os_kernel as protocol;','store':'extern crate semio_os_kernel as store;','value_derive':'extern crate semio_framework_value_derive as value_derive;'}
# extern aliases on the crate roots that read them
for name,(lib,test) in sorted(files.items()):
    if name==P: continue
    key=KEY[name[len(P)+1:]]
    root=E+'/'+CRATES[key][2]
    body=mask(texts(lib|test))
    need=[l for a,l in EXTERN.items() if re.search(r'(?<![A-Za-z0-9_.:])%s::'%a,body)]
    s=read(root,True)
    need=[l for l in need if l not in s]
    if need:
        head=re.match(r'(?:(?://!|#!\[)[^\n]*\n|\n)*',s).end()
        s=s[:head]+'\n'+'\n'.join(need)+'\n'+s[head:]
        target=OUT+'/'+root
        if not os.path.exists(target):
            raise SystemExit('extern line for an unchanged root '+root)
        crlf=b'\r\n' in open(target,'rb').read()
        open(target,'w',encoding='utf-8',newline='').write(s.replace('\n','\r\n') if crlf else s)

DEPS={}; DEV={}
for name,(lib,test) in sorted(files.items()):
    if name==P: continue
    key=KEY[name[len(P)+1:]]; home=pkg_dir(key)
    own=NAME[key]
    deps=idents(texts(lib))-{own}
    dev=idents(texts(test))-{own} if test else set()
    body=mask(texts(test)) if test else ''
    feats={}
    if dev:
        if 'artifact_app_laws' in body: feats['semio-plugin']=['artifact-app-testing']
        if re.search(r'mutation_laws|protocol_laws|mutation_testing',body): feats['semio-os-kernel']=['protocol-laws','mutation-testing']
        if re.search(r'stdio_contract::testing|contract::testing',body): feats['semio-s-artifact-stdio-contract']=['testing']
        if 'testkit' in body: feats['semio-s-artifact-stdio-xlsx-base-mutations']=['testkit']
    dev=(dev-deps)|set(feats)
    unknown=(deps|dev)-set(SPEC)
    if unknown: print('UNKNOWN',key,sorted(unknown))
    deps&=set(SPEC); dev&=set(SPEC)
    DEPS[own]=deps
    DEV[own]=dev
    head=('[package]\nworkspace = "%s"\nname = "%s"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\ndescription = "%s"\n\n'
          '[package.metadata.semio]\nrole = "artifact"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "../../🦀️.rs"\n\n[dependencies]\n')%(os.path.relpath(X,home),own,CRATES[key][3])
    out=head+''.join(line(d,home)+'\n' for d in sorted(deps))
    if dev: out+='\n[dev-dependencies]\n'+''.join(line(d,home,feats.get(d,()))+'\n' for d in sorted(dev))
    p=OUT+'/'+home+'/Cargo.toml'; os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w',encoding='utf-8').write(out)

# cycles, dev edges included only for the report
def cycle(graph):
    state={}
    def go(n,path):
        state[n]=1
        for d in graph.get(n,()):
            if state.get(d)==1: return path+[n,d]
            if not state.get(d):
                c=go(d,path+[n])
                if c: return c
        state[n]=2
    for n in graph:
        if not state.get(n):
            c=go(n,[])
            if c: return c
print('cycle:',cycle(DEPS),'with dev edges:',cycle({n:DEPS[n]|DEV[n] for n in DEPS}))
short=lambda n:n.replace('semio-s-artifact-stdio-xlsx-base-','')
for n,d in DEPS.items(): print(short(n),'->',sorted(short(x) for x in d if x.startswith('semio-s-artifact-stdio-xlsx')))

# ---- the existing manifests: lines to add
REG={}
def add(manifest,used_lib,used_dev):
    doc=tomllib.load(open(path_of(manifest,False),'rb'))
    have=set(doc.get('dependencies',{})); havedev=set(doc.get('dev-dependencies',{}))
    a=sorted(d for d in used_lib-have if d in SPEC)
    b=sorted(d for d in used_dev-have-havedev-set(a) if d in SPEC and d!=doc['package']['name'])
    if a or b: REG[manifest]=([line(d,os.path.dirname(manifest)) for d in a],[line(d,os.path.dirname(manifest)) for d in b])
def closure(start):
    seen=set()
    def walk(f,test):
        if f in seen or not path_of(f,True): return
        seen.add(f)
    return seen
# root base crate
lib,test=files[P]
basem=B+'/📦️packages/🦀️rust/Cargo.toml'
integration=tomllib.load(open(path_of(basem,False),'rb')).get('test',[])
def crate_files(manifest):
    """Lib and test files of an existing package by walking its roots."""
    doc=tomllib.load(open(path_of(manifest,False),'rb')); d=os.path.dirname(manifest)
    roots=[(os.path.normpath(os.path.join(d,doc.get('lib',{}).get('path','src/lib.rs'))),False)]+[(os.path.normpath(os.path.join(d,t['path'])),True) for t in doc.get('test',[])]
    out=([],[])
    for f,is_test in roots:
        if not path_of(f,True): continue
        ms=[]; r=Mod('r',None,True,f,is_test); parse(r,read(f,True),f,True,ms)
        for m in ms: out[1 if m.test else 0].append(m.file)
    return set(out[0]),set(out[1])-set(out[0])
for rel in sorted(MAN):
    doc=tomllib.load(open(MAN[rel],'rb'))
    if 'package' not in doc: continue
    if not any(k.startswith('semio-s-artifact-stdio-xlsx-base') and not k.endswith(('-mutations','-model')) for k in list(doc.get('dependencies',{}))+[doc['package']['name']]): continue
    lib,test=crate_files(rel)
    mine=lambda s:{d for d in s if d.startswith('semio-s-artifact-stdio-xlsx-base-') and d in NAME.values()}
    add(rel,mine(idents(texts(lib))),mine(idents(texts(test))) if test else set())
json.dump(REG,open(OUT_+'/registration.json','w'),ensure_ascii=False,indent=1)
for m,(a,b) in REG.items(): print('REG',m.replace(X+'/',''),len(a),len(b))

# ---- dependencies the base crate no longer reads itself
lib,test=files[P]
doc=tomllib.load(open(path_of(basem,False),'rb'))
tlib,ttest=crate_files(basem)
read_lib=idents(texts(tlib)); read_test=read_lib|idents(texts(ttest|test))
# a library name that differs from its package name is named by macros alone, so it never leaves
gone=[d for d in doc['dependencies'] if d not in read_lib and d not in (doc['package']['name'],'semio-framework-pack')]
REMOVE={basem:{'unused':gone,'onlyTests':[d for d in gone if d in read_test],'dead':[d for d in gone if d not in read_test]}}
json.dump(REMOVE,open(OUT_+'/removals.json','w'),ensure_ascii=False,indent=1)
print('base no longer reads:',REMOVE[basem])
otext='\n'.join(read(f['path'],False) for f in json.load(open(W+'/files-semio-s-artifact-stdio-xlsx-base.json'))['files'] if f['path'].endswith('.rs'))
before=idents(otext)
REMOVE={basem:{'drop':[d for d in gone if d in before and d not in read_test],'toDev':[d for d in gone if d in before and d in read_test]}}
json.dump(REMOVE,open(OUT_+'/removals.json','w'),ensure_ascii=False,indent=1)
print('because of the split:',REMOVE[basem])
