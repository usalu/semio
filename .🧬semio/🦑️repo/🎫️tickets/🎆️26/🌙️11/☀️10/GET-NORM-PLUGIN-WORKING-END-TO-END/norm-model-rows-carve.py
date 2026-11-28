import os,re,sys,json,collections
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from parse_items import split_items,head
__file__=os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)),'norm-plumb.py'))
exec(open(__file__,encoding='utf8').read())
V='️'
def carve(famdir,pref,ver,groups,apply):
    fam=f'{NORM}/🗿️artifacts/{famdir}'
    snap=fam+'/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot'
    text=open(snap+'/🦀️.rs',encoding='utf8').read()
    assert '🧱️RowGroups' not in text
    g_of={n:g[1] for g in groups for n in g[2]}
    cname=lambda s:f'semio-s-artifact-norm-{ver}-model-rows-{s}'
    def owner(it):
        h=head(it);m=re.match(r'pub (?:struct|enum) (\w+)',h) or re.match(r'impl(?:<[^>]*>)? (?:[\w:<>]+ for )?(\w+)',h)
        return m.group(1) if m else None
    buckets={g[1]:[] for g in groups};root=[]
    for it in split_items(text):
        o=owner(it)
        if o in g_of:
            ls=it.split('\n');keep=[l for l in ls if l.startswith('//#')]
            buckets[g_of[o]].append('\n'.join(l for l in ls if not l.startswith('//#')).strip('\n'))
            if keep:root.append('\n'.join(keep))
        else:root.append(it)
    missing=[n for n in g_of if not any(re.search(r'pub (?:struct|enum) %s\b'%n,b) for v in buckets.values() for b in v)]
    if missing:raise SystemExit('missing '+str(missing))
    pubs={g:[n for n in g_of if g_of[n]==g] for g in buckets}
    deps={g:{} for g in buckets}
    for g,its in buckets.items():
        body='\n'.join(its)
        for n,og in g_of.items():
            if og!=g and re.search(r'\b%s\b'%n,body):deps[g].setdefault(og,[]).append(n)
    mf=open(snap+'/📦️packages/🦀️rust/Cargo.toml',encoding='utf8').read()
    dl=re.search(r'\[dependencies\]\n(.*?)\n\n',mf,re.S).group(1).split('\n')
    skip=('model-sqlite-ddl','model-proto','model-json-schema','model-graphql','model-typescript','app-surface','semio-plugin ','semio-plugin=')
    fam_deps=[l for l in dl if not any(s in l for s in skip)]
    hb='''#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;
'''
    new=[];summary={}
    for emoji,g,ns in groups:
        d=f'{snap}/🧱️rows/{emoji}{V}{g}';man=f'{d}/📦️packages/🦀️rust'
        body='\n\n'.join(buckets[g])
        uses=[]
        if re.search(r'\bAnnexChoice\b',body):uses.append('use semio_s_plugin_norm_compliance::AnnexChoice;')
        for og,names in sorted(deps[g].items()):uses.append(f'use {cname(og).replace("-","_")}::{{{", ".join(sorted(names))}}};')
        lines=[]
        for l in fam_deps:
            m=re.search(r'path = "([^"]+)"',l)
            if m:
                tgt=os.path.normpath(os.path.join(snap+'/📦️packages/🦀️rust',m.group(1)));l=l.replace(m.group(1),os.path.relpath(tgt,man))
            lines.append(l)
        lines+=[f'{cname(og)} = {{ workspace = true }}' for og in sorted(deps[g])]
        feat='["dep:serde", "semio-s-plugin-norm-compliance/test-support"'+''.join(f', "{cname(og)}/test-support"' for og in sorted(deps[g]))+']'
        manifest=f'''[package]
workspace = "{os.path.relpath(fam,man)}"
name = "{cname(g)}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "{pref[:2]} {pref[2:]} model rows ({g})"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
'''+'\n'.join(lines)+f'\n\n[features]\ntest-support = {feat}\n'
        src=f'//! 🧱️ {pref[:2].upper()} {pref[2:]} model rows ({g}): {len(ns)} row and vocabulary types of the snapshot with their display and key helpers.\n\n'+hb+'\n'+('\n'.join(uses)+'\n\n' if uses else '')+body+'\n'
        new.append((cname(g),emoji+V+g));summary[g]=(len(buckets[g]),len(ns),{k:len(v) for k,v in deps[g].items()})
        if apply:
            os.makedirs(man,exist_ok=True);open(d+'/🦀️.rs','w',encoding='utf8').write(src);open(man+'/Cargo.toml','w',encoding='utf8').write(manifest)
    mount='//#region 🧱️RowGroups\n'+'\n'.join(f'pub use {cname(g).replace("-","_")}::{{{", ".join(sorted(pubs[g]))}}};' for g in buckets)+'\n//#endregion 🧱️RowGroups\n'
    out='\n'.join(root);i=out.index('use framework_schema::ArtifactSchema;')+len('use framework_schema::ArtifactSchema;')
    out=out[:i]+'\n\n'+mount+out[i:]
    if apply:
        open(snap+'/🦀️.rs','w',encoding='utf8').write(out)
        plumb_rows(famdir,ver,f'semio-s-artifact-norm-{ver}-model',new,snap,)
    return summary
G=lambda e,s,t:(e,s,t)
spec={'en1998':('🫨️en1998','En1998','en1998',[
 G('📦','loads',['En1998VariableAction','ImposedCategory']),
 G('🏢','buildings',['En1998Building','En1998System','En1998Storey','En1998Member','En1998Diaphragm','En1998TieBeam','En1998CriticalRegion','AnalysisDirection','DuctilityClass','StructuralMaterial','SystemType','MemberKind','StiffnessBasis','DriftLimitClass','T1Method','DiaphragmMaterial']),
 G('🌉','bridges',['En1998Bridge','En1998Pier','En1998PierBase','En1998Bearing','En1998Joint','En1998IsolationSystem','BearingDevice','PierStiffnessBasis']),
 G('⛰','geotechnical',['En1998Site','En1998SoilLayer','En1998Foundation','En1998RetainingWall','En1998Slope','En1998Accelerogram','DeGroundCombo','EnGroundType','EnSpectrumType','ImportanceClass']),
 G('🏭','assets',['En1998Assessment','En1998Silo','En1998Tank','En1998Tower','En1998Placement','AnalysisMethodChoice','KnowledgeLevel','LimitState'])])}
if __name__=='__main__':
    print(json.dumps(carve(*spec[sys.argv[1]],apply=sys.argv[2]=='apply'),ensure_ascii=False))
