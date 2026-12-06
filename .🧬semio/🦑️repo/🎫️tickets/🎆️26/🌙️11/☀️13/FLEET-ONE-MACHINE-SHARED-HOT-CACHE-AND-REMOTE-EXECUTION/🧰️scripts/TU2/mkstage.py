import os,json,hashlib,shutil,sys,re
LIVE='/Users/ueli/Documents/semio/'
S='/Users/ueli/semio-wave-sp/1205/TU2/'
OV=S+'ov/'
TU1A='/Users/ueli/semio-wave-sp/1205/TU1/TU1a/tree/'
TU1B='/Users/ueli/semio-wave-sp/1205/TU1/TU1b/tree/'
F='🧰️framework/'
L=F+'🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/'
G=F+'🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/'
N=F+'🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/'
A=N+'🎟️admission/'
sha=lambda b:hashlib.sha256(b).hexdigest()
def rb(p): return open(p,'rb').read() if os.path.exists(p) else None
def text(path): return rb(OV+path).decode('utf8')
def cut(s,start,end,what):
    a=s.index(start);b=s.index(end,a) if end else len(s)
    return s[:a]+s[b:]
def a_json(s): return s.replace('''  "landing": {
    "refusedKinds": ["crate", "source-files", "source-bytes"]
  },
''','')
def a_ts(s):
    return cut(s,'/** 🚧️ The rows that refuse a landing','/** 🖨️ Renders a report in one language','refusals')
def a_tests(s):
    s=cut(s,'const closureOf=',None,'gate tests')
    s=s.replace('limitsRefusalsV1,limitsRunEveryPageV1,','').replace('mkdtempSync,rmSync,statSync,writeFileSync','mkdtempSync,rmSync,writeFileSync')
    return s.rstrip('\n')+'\n'
parts={
 'TU2a':dict(after='TU1b',title="Native Limits Check Sizes Each Compiler Unit From The Authored Row Of The Checked Tree Like The TypeScript Check: Test Units Inherit Library Rows, Generated Includes Join No Closure",
  files={
   N+'🦀️.rs':(None,LIVE),
   L+'🦀️crates/🦀️.rs':(None,LIVE),
   L+'⌨️command/📋️report/🦀️.rs':(None,LIVE),
   L+'⌨️command/🦀️.rs':(None,LIVE),
   L+'👁️watch/🦀️.rs':(None,LIVE),
   L+'🔣️.json':(a_json,LIVE),
   L+'🟦️.ts':(a_ts,TU1A),
   L+'🧪️tests/🟦️.ts':(a_tests,LIVE),
   L+'🧪️tests/🦀️crates/🦀️.rs':(None,None),
   L+'⌨️command/🧪️tests/unit-report.json':(None,None),
   L+'⌨️command/🧪️tests/🟦️.ts':(None,LIVE),
   A+'🧪️tests/🟦️.ts':(None,TU1B),
  }),
 'TU2b':dict(after='TU2a',title="Land Gate Refuses A Crate Over The Boundary The Build Admission Resolves For One Of Its Units And Only Warns For A Merely Near Crate, Checking Every Page Of Crates A Change Touches",
  files={
   G+'🔬️gates/🟦️.ts':(None,LIVE),
   G+'📖️texts/🔣️.json':(None,LIVE),
   L+'🟦️.ts':(None,S+'TU2a/tree/'),
   L+'🔣️.json':(None,S+'TU2a/tree/'),
   L+'🧪️tests/🟦️.ts':(None,S+'TU2a/tree/'),
  }),
}
def build(name):
    d=S+name+'/'
    if os.path.exists(d): shutil.rmtree(d)
    os.makedirs(d+'tree');os.makedirs(d+'base')
    bases={}
    for f,(variant,src) in parts[name]['files'].items():
        content=text(f)
        if variant: content=variant(content)
        content=content.encode('utf8')
        base=None if src is None else rb(src+f)
        if src is not None and base is None: base=rb(LIVE+f)
        bases[f]=sha(base) if base is not None else None
        if base is not None: open(d+'base/'+sha(base),'wb').write(base)
        os.makedirs(os.path.dirname(d+'tree/'+f),exist_ok=True)
        open(d+'tree/'+f,'wb').write(content)
    assert len(parts[name]['title'])<=200,len(parts[name]['title'])
    json.dump({'version':1,'id':name,'lane':'TU2','title':parts[name]['title'],'bases':bases,'deletes':[]},open(d+'stage.json','w',encoding='utf8'),ensure_ascii=False,indent=1)
    print(name,len(bases),'files')
for n in sys.argv[1:]: build(n)
