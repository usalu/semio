import os,json,hashlib,shutil,sys
LIVE='/Users/ueli/Documents/semio/'
S='/Users/ueli/semio-wave-sp/1205/TU1/'
W=S+'w/'
SA='/Users/ueli/semio-wave-sp/1205/RS48/SA1h/tree/'
CL='/Users/ueli/semio-wave-sp/1205/CL4/CL4c/tree/'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/'
A='🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/'
C='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/'
H='🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/🌱️staged/🧪️tests/'
P=C+'🔣️policy.json'
sha=lambda b:hashlib.sha256(b).hexdigest()
def rb(p): return open(p,'rb').read() if os.path.exists(p) else None
A_FILES={L+'🦀️crates/🟦️.ts':SA,L+'🟦️.ts':SA,L+'🧪️tests/🦀️crates/🟦️.ts':LIVE}
A_TREE={L+'🧪️tests/🦀️crates/🟦️.ts':S+'a-crates-test.ts'}
B_FILES={'🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/🧫️fixtures/source-boundary.json':LIVE,A+'🟦️.ts':SA,A+'🧬️schema/🔣️.json':LIVE,C+'🧬️schema/🔣️.json':LIVE,P:CL,A+'🧪️tests/🟦️.ts':LIVE,A+'🧪️tests/🔣️.json':LIVE,H+'envelope.test.ts':LIVE,H+'envelope.json':LIVE,L+'🧪️tests/🦀️crates/🟦️.ts':'A'}
parts={
 'TU1a':dict(files=A_FILES,tree=A_TREE,title='Limits Check Measures Every Compiler Unit Against The Row The Build Admission Resolves For It, So Edit-Time Near And Over Findings Match The Gate For Crates With An Authored Ceiling'),
 'TU1b':dict(files=B_FILES,tree={},title="A Crate's Test Unit Takes The Source Boundary Row Of Its Library: Test Rows Leave The Caching Policy And Schema, The Admission Resolver And The Limits Check Size The Test Unit From The Library Row"),
}
def build(name):
    d=S+name+'/'
    if os.path.exists(d): shutil.rmtree(d)
    os.makedirs(d+'tree');os.makedirs(d+'base')
    bases={}
    for f,src in parts[name]['files'].items():
        if name=='TU1b' and f==P:
            sys.path.insert(0,os.path.dirname(__file__) if '__file__' in dir() else '.')
        tree=parts[name]['tree'].get(f) or W+f
        if src=='A':
            base=rb(S+'TU1a/tree/'+f)
        elif src==LIVE: base=rb(LIVE+f)
        else:
            base=rb(src+f) if rb(src+f) is not None else rb(LIVE+f)
        content=rb(tree)
        assert content is not None,f
        if name=='TU1b' and f==P:
            from policy import convert
            content=convert(base.decode('utf8')).encode('utf8')
        bases[f]=sha(base) if base is not None else None
        if base is not None: open(d+'base/'+sha(base),'wb').write(base)
        os.makedirs(os.path.dirname(d+'tree/'+f),exist_ok=True)
        open(d+'tree/'+f,'wb').write(content)
    json.dump({'version':1,'id':name,'lane':'TU1','title':parts[name]['title'],'bases':bases,'deletes':[]},open(d+'stage.json','w',encoding='utf8'),ensure_ascii=False,indent=1)
    assert len(parts[name]['title'])<=200,len(parts[name]['title'])
    print(name,len(bases),'files')
for n in sys.argv[1:]: build(n)
