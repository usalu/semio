import os,re,glob,sys
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import minitoml as tomllib
B='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep'
ws=tomllib.load(open(B+'/Cargo.toml','rb'))['workspace']['dependencies']
def libname(man,key):
    d=man['dependencies' if key in man.get('dependencies',{}) else 'dev-dependencies'][key]
    if isinstance(d,str): return key.replace("-","_")
    if isinstance(d,dict) and d.get('workspace'): d=ws[key]; base=B
    else: base=man['_dir']
    if 'path' not in d: return key.replace('-','_')
    mp=os.path.normpath(os.path.join(base,d['path'],'Cargo.toml'))
    if not os.path.exists(mp): return '??MISSING '+mp
    t=tomllib.load(open(mp,'rb'))
    if 'package' in d and t['package']['name']!=d['package']: return '??NAME '+t['package']['name']
    if key!=t['package']['name'] and 'package' in d: return key.replace('-','_')
    if key!=t['package']['name']: return '??KEYMISMATCH '+t['package']['name']
    return t.get('lib',{}).get('name',key).replace('-','_')
def closure(f,seen,tests):
    f=os.path.normpath(f)
    if f in seen: return
    assert os.path.exists(f),f
    seen[f]=open(f).read(); path=None
    for l in seen[f].splitlines():
        s=l.strip()
        m=re.match(r'#\[path\s*=\s*"([^"]+)"\]',s)
        if m: path=m[1]; continue
        md=re.match(r'(?:pub(?:\([a-z]+\))? )?mod (\w+);',s)
        if md:
            d=os.path.dirname(f)
            if not path: raise Exception('mod without path '+f+' '+s)
            closure(os.path.join(d,path),seen,tests); path=None
        elif s and not s.startswith('#'): path=None
for man in sys.argv[1:]:
    mp=os.path.join(B,man); m=tomllib.load(open(mp,'rb')); m['_dir']=os.path.dirname(mp)
    seen={}; closure(os.path.join(m['_dir'],m['lib']['path']),seen,True)
    for t in m.get('test',[]): closure(os.path.join(m['_dir'],t['path']),seen,True)
    text='\n'.join(re.sub(r'//.*','',v) for v in seen.values())
    lib=sum(1 for _ in seen)
    print('=====',man,'files',len(seen))
    libs={}
    for sec in ('dependencies','dev-dependencies'):
        for k in m.get(sec,{}):
            n=libname(m,k); libs[n]=sec
            used=re.search(r'\b'+re.escape(n)+r'\s*(::|;| as )|use '+re.escape(n)+r'\b',text) if not n.startswith('??') else None
            if not used: print('  UNUSED' if not n.startswith('??') else '  PROBLEM',sec,k,n)
    for n in sorted(set(re.findall(r'(?<![\w:.])(semio_[a-z0-9_]+|neural_engine|flow_extension_sdk|flow|pack|parry3d|serde_json)(?=::)',text))|set(re.findall(r'^\s*(?:pub )?use (semio_[a-z0-9_]+)',text,re.M))):
        if n not in libs: print('  UNDECLARED',n)
