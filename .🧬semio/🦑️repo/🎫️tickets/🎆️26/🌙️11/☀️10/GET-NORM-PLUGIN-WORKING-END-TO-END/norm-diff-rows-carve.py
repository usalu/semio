import re,os,sys,subprocess,json,collections
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'norm-diff-rows-lib.py'),encoding='utf8').read())
V='️'
R='/Users/ueli/Documents/semio'
NORM=R+'/✏️s/🔌️plugins/📕️norm'
def row_of2(it):
    m=re.search(r'Key extractor of the foreign `(\w+)` rows',it)
    if m:return m.group(1)
    r=row_of(it)
    if r:return r
    m=re.search(r'pub struct (\w+)Key;',it)
    return m.group(1) if m else None
def carve(famdir,pref,ver,diffname,groups,apply):
    fam=f'{NORM}/🗿️artifacts/{famdir}'
    base=fam+'/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff'
    p=base+'/🦀️.rs'
    src=open(p,encoding='utf8').read()
    a=src.index('use semio_s_artifact_norm_');a=src.index('\n',a)+1
    b=src.index('pub struct '+diffname)
    lines=src[:b].split('\n');k=len(lines)-1
    while k>0 and lines[k-1].strip().startswith(('#[','///','//#region')):k-=1
    b2=len('\n'.join(lines[:k]))+1
    region=src[a:b2]
    region='\n'.join(l for l in region.split('\n') if not l.startswith(('//#region 🔖️Rows','//#endregion 🔖️Rows')))
    its=items(region)
    owner={t:g for g in groups for t in g[2]}
    out={g[1]:[] for g in groups};names={g[1]:[] for g in groups};defined={g[1]:[] for g in groups}
    for it in its:
        r=row_of2(it)
        if r is None or r not in owner:raise SystemExit('unassigned item: '+it[:200])
        g=owner[r][1];out[g].append(it)
        for m in re.finditer(r'pub (?:struct )?(%s\w*|\w+?(?:Key|Patch|Rows|Delta))(?= of| \{|;)'%pref,it):
            if m.group(1) not in defined[g]:defined[g].append(m.group(1))
        for m in re.finditer(r'(?:removal|insertion|relocation|modification): (\w+)',it):
            defined[g].append(m.group(1))
    assert sum(len(v) for v in out.values())==len(its)
    allnames=sorted({n for v in defined.values() for n in v})
    pat='|'.join(allnames)
    skip=base+'/🧱️rows'
    used=set()
    own=subprocess.run(['git','-C',R,'grep','-h','-o','-w','-E',pat,'--','*.rs'],capture_output=True,text=True).stdout.split()
    cnt=collections.Counter(own)
    resid=src[:a]+src[b2:]
    for n in allnames:
        if re.search(r'\b%s\b'%n,resid):used.add(n)
    # idents used anywhere outside the diff file itself: occurrences beyond those in the original file
    orig=collections.Counter(re.findall(pat,src))
    for n in allnames:
        if cnt[n]>orig[n]:used.add(n)
    for n in allnames:
        if n.endswith(('Patch','Delta','Rows')):used.add(n)
    hdr='''//! 🧱️ {P} diff rows ({slug}): the sparse field patch, key extractor and keyed row delta of {n} document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

'''
    mf=open(base+'/📦️packages/🦀️rust/Cargo.toml',encoding='utf8').read()
    def dep(name):
        m=re.search(r'^%s = (\{[^\n]*\})$'%re.escape(name),mf,re.M)
        if not m:raise SystemExit('dep '+name)
        v=m.group(1)
        return f'{name} = '+re.sub(r'path = "((?:\.\./)+)',lambda mm:'path = "../../'+mm.group(1),v)
    deps=['semio-os-kernel','semio-framework-schema','semio-framework-dsl-record','semio-framework-value','semio-framework-value-derive',f'semio-s-artifact-norm-{ver}-model']
    summary={}
    use_lines=[]
    for folder,slug,types in groups:
        text='\n'.join(out[slug])
        extra=sorted({m.group(1).replace('_','-') for m in re.finditer(r'\b(semio_[a-z0-9_]+)::',text)}-set(deps))
        gdeps=deps+[x for x in extra if x not in deps]
        crate=f'semio-s-artifact-norm-{ver}-diff-rows-{slug}'
        d=f'{base}/🧱️rows/{folder}'
        man=f'''[package]
workspace = "../../../../../../../../../.."
name = "{crate}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "{pref[:2]} {pref[2:]} diff rows ({slug})"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
serde = {{ workspace = true, optional = true }}
'''+'\n'.join(dep(x) if x in('semio-framework-dsl-record','semio-framework-value') else (f'{x} = {{ workspace = true }}') for x in gdeps)+f'''

[features]
test-support = ["dep:serde", "semio-s-artifact-norm-{ver}-model/test-support"'''+''.join(f', "{x}/test-support"' for x in extra)+']\n'
        man=man.replace('description = "En 1998','description = "EN 1998').replace('description = "En 1997','description = "EN 1997')
        exp=sorted(n for n in defined[slug] if n in used)
        exp=list(dict.fromkeys(exp))
        use_lines.append(f'pub use {crate.replace("-","_")}::{{{", ".join(exp)}}};')
        summary[slug]=dict(crate=crate,folder=folder,items=len(out[slug]),exports=len(exp),extra=extra)
        if apply:
            os.makedirs(d+'/📦️packages/🦀️rust',exist_ok=True)
            open(d+'/🦀️.rs','w',encoding='utf8').write(hdr.format(P=pref[:2].upper()+' '+pref[2:],slug=slug,n=len(types))+'\n'.join(out[slug])+'\n')
            open(d+'/📦️packages/🦀️rust/Cargo.toml','w',encoding='utf8').write(man)
    new=src[:a]+'//#region 🧱️RowGroups\n'+'\n'.join(use_lines)+'\n//#endregion 🧱️RowGroups\n\n'+src[b2:]
    if apply:open(p,'w',encoding='utf8').write(new)
    return summary
if __name__=='__main__':
    G=lambda e,s,t:(e+V+s,s,t)
    spec={
     'en1998':('🫨️en1998','En1998','en1998','En1998Diff',[
      G('🏢','buildings',['En1998Building','En1998System','En1998Storey','En1998Member','En1998Diaphragm','En1998TieBeam','En1998CriticalRegion']),
      G('🌉','bridges',['En1998Bridge','En1998Pier','En1998PierBase','En1998Bearing','En1998Joint','En1998IsolationSystem']),
      G('⛰','geotechnical',['En1998SoilLayer','En1998Foundation','En1998RetainingWall','En1998Slope','En1998Accelerogram']),
      G('🏭','assets',['En1998Assessment','En1998Silo','En1998Tank','En1998Tower','En1998Placement','En1998VariableAction'])]),
     'en1997':('🌍️en1997','En1997','en1997','En1997Diff',[
      G('🏗','foundations',['SpreadFoundation','FoundationLoadCase','Pile','PileGroup','PileTestProfile','Placement']),
      G('🧱','retention',['RetainingWall','EmbeddedWall','Anchor','AnchorTest','Slope','UpliftCase']),
      G('🪨','ground',['SoilLayer','LayerWater','CharacteristicBasis','Investigation','InvestigationReading','LabTest','LabPoint'])])}
    a=spec[sys.argv[1]]
    print(json.dumps(carve(*a,apply=sys.argv[2]=='apply'),ensure_ascii=False,indent=1))
