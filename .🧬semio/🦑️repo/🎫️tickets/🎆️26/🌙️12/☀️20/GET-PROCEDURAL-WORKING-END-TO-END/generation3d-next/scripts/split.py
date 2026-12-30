import re,os,shutil,glob,sys
ROOT=sys.argv[1]
B=ROOT+'/🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean'
L=B+'/🧵️stitch'
rd=lambda p:open(p).read()
def wr(p,s):
    os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w').write(s)
code=lambda s:re.sub(r'//[^\n]*','',s)
def used(n,t): return re.search(r'\b%s\b'%n,t) is not None
MODS=[('refusal','🚫️refusal'),('aabb_math','📏️aabb-math'),('point_probe','🎯️point-probe'),('containment','🫙️containment'),('imprint_face_pairs','🖇️imprint-face-pairs'),('imprint_vertices_and_edges','🔗️imprint-vertices-and-edges'),('classification_and_coincidence','🏷️classification-and-coincidence'),('stitch_and_cleanup','🧵️stitch-and-cleanup'),('mesh_preview_and_shell_helpers','👁️mesh-preview-and-shell-helpers')]
lib=rd(B+'/🦀️.rs')
# aabb + stage
a=rd(B+'/📏️aabb-math-and-stage/🦀️.rs')
i=a.index('// #region 🔖️Stage')
math=a[:i].rstrip()+'\n'
math=re.sub(r'//! 📏️[^\n]*\n','//! 📏️ Bounding box arithmetic and the model tolerance of a boolean. See [`super`].\n',math)
stage='//! 🪜️ The boolean as a staged operation. See [`super`].\n\nuse super::*;\n\n'+a[i:]
# containment out of fast paths
f=rd(B+'/⚡️fast-paths/🦀️.rs')
i=f.index('// #region 🔖️Containment'); j=f.index('// #endregion 🔖️Containment\n')+len('// #endregion 🔖️Containment\n')
contain='//! 🫙️ The stepped sampling proof that one solid lies inside another. See [`super`].\n\nuse super::*;\nuse semio_framework_3d_brep_construction::staged::Rung;\n\n'+f[i:j]
fast=f[:i]+f[j:].lstrip('\n')
os.makedirs(L)
for m,d in MODS:
    if m=='aabb_math': wr(L+'/'+d+'/🦀️.rs',math)
    elif m=='containment': wr(L+'/'+d+'/🦀️.rs',contain)
    else: shutil.move(B+'/'+d,L+'/'+d)
os.remove(B+'/📏️aabb-math-and-stage/🦀️.rs'); os.rmdir(B+'/📏️aabb-math-and-stage')
wr(B+'/🪜️stage/🦀️.rs',stage); wr(B+'/⚡️fast-paths/🦀️.rs',fast)
for p in glob.glob(L+'/*/🦀️.rs'):
    s=rd(p).replace('pub(super) ','pub ').replace('pub(crate) ','pub ').replace('super::fast_paths::Containment','super::containment::Containment')
    wr(p,s)
low={m:rd(L+'/'+d+'/🦀️.rs') for m,d in MODS}
lowtests=''.join(rd(p) for p in glob.glob(L+'/*/🧪️tests/*/🦀️.rs'))
defs={}
for m,s in low.items():
    for x in re.finditer(r'^pub (?:fn|struct|enum|const|type) (\w+)',s,re.M): defs[x[1]]=m
# require helpers move down
vs=lib.index('// 🚫️async',lib.index('// #region 🔖️Validate'))
pn=lib.index('// 🚫️async',lib.index('fn require_solid('))
helpers=lib[vs:pn]
helpers=helpers.replace('fn require_tol','/// 📏️ Refuses a tolerance that is not positive and finite.\npub fn require_tol',1).replace('fn require_solid','/// 🔎️ Refuses a solid the body does not hold.\npub fn require_solid',1)
lib=lib[:vs]+lib[pn:]
defs['require_tol']=defs['require_solid']=None
topfiles=[p for p in glob.glob(B+'/**/🦀️.rs',recursive=True) if not p.startswith((L,B+'/🧭️',B+'/🧱️',B+'/🧪️tests/🔬️unit')) and p!=B+'/🦀️.rs']
# top lib body
body=lib
for m,d in MODS:
    body=body.replace('#[path = "%s/🦀️.rs"]\nmod %s;\n'%(d,m),'use semio_framework_3d_brep_boolean_stitch::%s;\n'%m)
body=body.replace('#[path = "📏️aabb-math-and-stage/🦀️.rs"]\nmod aabb_math_and_stage;\n','#[path = "🪜️stage/🦀️.rs"]\nmod stage;\n')
body=body.replace('pub use aabb_math_and_stage::{model_tolerance, BooleanStage};','use semio_framework_3d_brep_boolean_stitch::aabb_math;\npub use aabb_math::model_tolerance;\npub use stage::BooleanStage;')
body=body.replace('use fast_paths::{screen, solid_wholly_inside};','use fast_paths::screen;\nuse semio_framework_3d_brep_boolean_stitch::containment;')
# strip old per-module use lines, rebuild from actual usage
body=re.sub(r'^(?:pub )?use (?:refusal|aabb_math_and_stage|aabb_math|point_probe|imprint_face_pairs|imprint_vertices_and_edges|classification_and_coincidence|stitch_and_cleanup|mesh_preview_and_shell_helpers)::[^\n]*\n','',body,flags=re.M)
toptext=code(''.join(rd(p) for p in topfiles))+code(re.sub(r'^use [^\n]*\n','',body,flags=re.M))
public={'refusal':['BooleanAdjustment','BooleanRefusal'],'mesh_preview_and_shell_helpers':['boolean_solid_mesh_preview'],'aabb_math':['model_tolerance']}
for m,d in MODS:
    names=[n for n,mm in defs.items() if mm==m and used(n,toptext) and n not in public.get(m,[]) and n!='Stage']
    line=''
    if m in public: line+='pub use %s::{%s};\n'%(m,', '.join(public[m]))
    if names: line+='use %s::{%s};\n'%(m,', '.join(names))
    key='use semio_framework_3d_brep_boolean_stitch::%s;\n'%m
    body=body.replace('pub use aabb_math::model_tolerance;\n','') if m=='aabb_math' else body
    assert key in body,m
    body=body.replace(key,key+line)
body=body.replace('// #region 🔖️Validate\n\n','// #region 🔖️Validate\n\nuse semio_framework_3d_brep_boolean_stitch::{require_solid, require_tol};\n\n')
# split imports
head_start=body.index('use std::collections'); head_end=body.index('// #region 🔖️Api')
imports=body[head_start:head_end]
stmts=re.findall(r'((?:#\[cfg\(test\)\]\n)?use [^\n]*;\n)',imports)
arr=re.search(r'^use semio_framework_3d_brep_boolean_arrangement::[^\n]*\n',lib,re.M)[0]
ces=re.search(r'^use clip_endpoint_snapping::[^\n]*\n',lib,re.M)[0]
body=body.replace(arr,'').replace(ces,'')
stmts+= [arr,ces]
def prune(st,text,testtext):
    pre=st.startswith('#[cfg')
    if pre: st=st[len('#[cfg(test)]\n'):]
    m=re.match(r'use (.*?)::\{(.*)\};\n',st)
    if m: path,names=m[1],[x.strip() for x in m[2].split(',') if x.strip()]
    else:
        m=re.match(r'use (.*)::(\w+);\n',st); path,names=m[1],[m[2]]
    last=lambda x:x.split(' as ')[-1].strip()
    reg=[n for n in names if not pre and used(last(n),text)]
    tst=[n for n in names if n not in reg and used(last(n),testtext+(text if pre else ''))]
    def fmt(l): return 'use %s::%s;\n'%(path,l[0] if len(l)==1 and ' as ' not in l[0] else '{'+', '.join(l)+'}') if l else ''
    return fmt(reg)+('#[cfg(test)]\n'+fmt(tst) if tst else '')
lowcode=code(''.join(low.values())+helpers)+ces
lowtestcode=code(lowtests)
lowimports=''.join(prune(st,lowcode,lowtestcode) for st in stmts if 'BooleanOp' not in st)
toptestfiles=[p for p in glob.glob(B+'/🧪️tests/*/🦀️.rs') if 'stepped' not in p and 'unit' not in p]
toptests=code(''.join(re.sub(r'^use super::\w+::[^\n]*\n','',rd(p),flags=re.M) for p in toptestfiles))
srcfiles=[p for p in topfiles if '/🧪️tests/' not in p]
topcode=code(body[body.index('// #region 🔖️Api'):])+code(''.join(rd(p) for p in srcfiles))
topcode=re.sub(r'^\s*(?:pub )?use [^\n]*\n','',topcode,flags=re.M)
for st in stmts:
    p=prune(st,topcode,toptests)
    if st in (arr,ces):
        anchor='#[path = "⏳️resumable-boolean-job/🦀️.rs"]'
        if p: body=body.replace(anchor,p+'\n'+anchor)
    elif p!=st: body=body.replace(st,p,1)
for m,d in MODS:
    key='use semio_framework_3d_brep_boolean_stitch::%s;\n'%m
    body=re.sub(r'^(?:pub )?use %s::[^\n]*\n'%m,'',body,flags=re.M)
    mine=[n for n,mm in defs.items() if mm==m and n!='Stage']
    pubs=public.get(m,[])
    reg=[n for n in mine if n not in pubs and used(n,topcode)]
    tst=[n for n in mine if n not in pubs and n not in reg and used(n,toptests)]
    fmt=lambda l:'use %s::%s;\n'%(m,l[0] if len(l)==1 else '{'+', '.join(l)+'}')
    line=('pub '+fmt(pubs) if pubs else '')+(fmt(reg) if reg else '')+('#[cfg(test)]\n'+fmt(tst) if tst else '')
    needed=bool(line) or used(m,topcode+code(''.join(rd(p) for p in toptestfiles)))
    body=body.replace(key,key+line if needed else '')
body=re.sub(r'\n{3,}','\n\n',body)
wr(B+'/🦀️.rs',body)
decl=''.join('#[path = "%s/🦀️.rs"]\npub mod %s;\n'%(d,m) for m,d in MODS)
lowlib='''//! 🧵️ The face level units of the exact boolean: refusals, bounds and tolerance, point classification, the containment proof,
//! the imprint of face pairs, coincidence and selection, and the stitch of the kept faces into shells and solids. The boolean
//! crate above drives them.

'''+lowimports+'''pub use semio_framework_3d_brep_boolean_certified::BooleanOp;

'''+decl
for m,d in MODS:
    names=[n for n,mm in defs.items() if mm==m and n!='Stage' and any(used(n,code(s)) for k,s in low.items() if k!=m) ]
    names+=[n for n,mm in defs.items() if mm==m and used(n,code(lowtests)) and n not in names]
    if names: lowlib+='use %s::{%s};\n'%(m,', '.join(names))
if used('intcurve_finite_bracket',''): pass
lowlib+='\n// #region 🔖️Validate\n\n'+helpers.rstrip()+'\n\n// #endregion 🔖️Validate\n'
wr(L+'/🦀️.rs',lowlib)
