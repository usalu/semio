import os,re
E='/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine'
S=E+'/🗃️session'
def rd(p): return open(p,encoding='utf8').read()
def wr(p,t):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    open(p,'w',encoding='utf8').write(t)
MOVED=['📮️native-publication','📐️solid-pattern','📥️mesh-publication','🚚️stepped-mesh-exchange','📦️planar-volume','🚚️shape-exchange','🔎️analysis-session','🏷️validation-gate-and-labels','🧵️wire-topology','🧱️primitive-and-curve-constructors','🩺️healing-exchange-and-tessellation','🔍️intersection-evaluation-and-measure']
CT=E+'/🧱️primitive-and-curve-constructors/🧪️tests'
CTN=E+'/🧪️tests/🧱️primitive-and-curve-constructors'
assert os.path.isdir(CT) and not os.path.exists(CTN) and not os.path.exists(S)
def cut(text,name):
    L=text.split('\n')
    at=next(i for i,l in enumerate(L) if re.match(r'    pub (?:const )?fn %s\b'%name,l))
    a=at
    while L[a-1].lstrip().startswith('///'): a-=1
    if L[at].rstrip().endswith('}') and L[at].count('{')==L[at].count('}'): b=at
    else: b=next(i for i in range(at+1,len(L)) if L[i]=='    }')
    block=L[a:b+1]
    del L[a:b+1]
    return '\n'.join(L),block
moved=[]
for rel,names in [('🔍️intersection-evaluation-and-measure',['surface_surface_intersect_sync','length_sync','bounding_box_sync','closest_point_sync','validate_sync','face_from_wire_sync','sew_faces_sync']),('🩺️healing-exchange-and-tessellation',['heal_solid_sync']),('🧱️primitive-and-curve-constructors',['planar_face_from_wire_sync'])]:
    p=f'{E}/{rel}/🦀️.rs'; t=rd(p)
    for n in names:
        t,b=cut(t,n); moved+=b
    wr(p,t)
p=f'{E}/🧱️primitive-and-curve-constructors/🦀️.rs'; t=rd(p)
new=t.replace('\n#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;\n','')
assert new!=t; wr(p,new.rstrip('\n')+'\n')
os.rename(CT,CTN)
os.makedirs(S)
for m in MOVED: os.rename(f'{E}/{m}',f'{S}/{m}')
wr(E+'/🎯️one-shot-solving/🦀️.rs','''//! 🎯️ The one-shot solves that plan and drive work above the session: the surface intersection, the length, the bounding box, the closest
//! point, the validation report, the face from a boundary, the sewing and the healing. See [`super`].

use super::*;

// #region 🔖️SyncApi
impl Brep {
'''+'\n'.join(moved)+'''
}
// #endregion 🔖️SyncApi
''')
DOC_UPPER={'validate_sync','boolean_job_sync','step_boolean_job_sync','operation_job_sync'}
for base,_,files in os.walk(S):
    for f in files:
        if not f.endswith('.rs'): continue
        p=os.path.join(base,f); t=rd(p)
        t=re.sub(r'\[`Brep::(\w+)`\]',lambda m: f'`Brep::{m[1]}`' if m[1] in DOC_UPPER else f'[`BrepSession::{m[1]}`]',t)
        out=[]
        for l in t.split('\n'):
            if not l.lstrip().startswith('//'): l=re.sub(r'\bBrep\b',"BrepSession",l)
            out.append(l)
        wr(p,'\n'.join(out))
