import re,sys,os,subprocess
M='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model'
LOCK=M+'/Cargo.lock'
BASE=['semio-s-artifact-stdio-ifc-2x3-base','semio-s-artifact-stdio-ifc-2x3-base-model']
PROV='semio-s-artifact-bim-model-ifc-2x3-stdio'
out=subprocess.run(['grep','-rIl','stdio-ifc-2x3-base','--include=Cargo.toml','✏️s/🔌️plugins/🏙️bim'],capture_output=True,text=True).stdout.split('\n')
mans=[m for m in out if m and m.startswith('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/') and m!='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml']
FACADE=M+'/📦️packages/🦀️rust/Cargo.toml'
A=M+'/🏅️standards/🔖️1/🪆️subsets/✳️any'
EXP=A+'/🚪️io/📤️export/🏗️ifc/📦️packages/🦀️rust/Cargo.toml'
IMP=A+'/🚪️io/📥️import/🏗️ifc/📦️packages/🦀️rust/Cargo.toml'
base='/🚪️io/📤️export/🏗️ifc/🧱️codec/🏭️stdio-2x3/📦️packages/🦀️rust'
prov_path={FACADE:'../../🏅️standards/🔖️1/🪆️subsets/✳️any'+base,EXP:'../../🧱️codec/🏭️stdio-2x3/📦️packages/🦀️rust',IMP:'../../../../📤️export/🏗️ifc/🧱️codec/🏭️stdio-2x3/📦️packages/🦀️rust'}
changed={}   # name -> (removed, added)
for m in mans:
    t=open(m).read()
    name=re.search(r'^name = "(.*?)"',t,re.M).group(1)
    n=t
    for b in BASE:
        n=re.sub(r'^'+re.escape(b)+r'(\.workspace = true| = \{[^\n]*\})\n','',n,flags=re.M)
    assert 'stdio-ifc-2x3-base' not in n,(m)
    added=False
    if m in prov_path:
        line=f'{PROV} = {{ path = "{prov_path[m]}"'
        if m==FACADE:
            n=n.replace('semio-s-artifact-stdio-json = { workspace = true }\n',line+' }\nsemio-s-artifact-stdio-json = { workspace = true }\n',1)
        else:
            n=n.replace('semio-s-artifact-stdio-json = { workspace = true }\n',line+', optional = true }\nsemio-s-artifact-stdio-json = { workspace = true }\n',1)
            n=n.replace('testkit = [','testkit = ["dep:'+PROV+'", ',1)
            n=n.replace('[dev-dependencies]\n','[dev-dependencies]\n'+line+' }\n',1)
        assert PROV in n,m
        added=True
    open(m,'w').write(n)
    changed[name]=added
# lock
t=open(LOCK).read()
blocks=t.split('[[package]]\n')
head=blocks[0];rest=blocks[1:]
new=[]
for b in rest:
    nm=re.search(r'name = "(.*?)"',b).group(1)
    if nm in changed:
        for x in BASE: b=b.replace(f' "{x}",\n','')
        if changed[nm]:
            deps=re.search(r'dependencies = \[\n(.*?)\]',b,re.S)
            items=re.findall(r' "(.*?)",\n',deps.group(1))+[PROV]
            items=sorted(set(items))
            b=b[:deps.start(1)]+''.join(f' "{i}",\n' for i in items)+b[deps.end(1):]
    new.append((nm,b))
prov_block=f'name = "{PROV}"\nversion = "0.1.0"\ndependencies = [\n "semio-s-artifact-bim-model-schema",\n "semio-s-artifact-stdio-contract",\n "semio-s-artifact-stdio-ifc-2x3-base",\n "semio-s-artifact-stdio-ifc-2x3-base-model",\n]\n\n'
i=[k for k,(n,_) in enumerate(new) if n=='semio-s-artifact-bim-model-ifc-2'][0]
new.insert(i+1,(PROV,prov_block))
open(LOCK,'w').write(head+''.join('[[package]]\n'+b for _,b in new))
print(len(mans),'manifests',sum(changed.values()),'with provider')
