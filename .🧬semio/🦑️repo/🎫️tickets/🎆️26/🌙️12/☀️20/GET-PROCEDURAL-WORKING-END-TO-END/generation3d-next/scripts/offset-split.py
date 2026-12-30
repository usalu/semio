import glob,re,os,shutil,difflib
ops=glob.glob('/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations')[0]
B=glob.glob(ops+'/*blend')[0]; O=glob.glob(ops+'/*offset')[0]
back='/private/tmp/claude-501/s/570836594161/scratchpad/backup-brep-offset'
if not os.path.exists(back):
    for d,n in ((B,'blend'),(O,'offset')): shutil.copytree(d,back+'/'+n)
rd=lambda p:open(p).read()
def wr(p,s):
    os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w').write(s)
def once(s,a,b):
    assert s.count(a)==1,(a,s.count(a)); return s.replace(a,b)

lib=rd(O+'/🦀️.rs')
i=lib.index('/// ↔️ Sets `pcurve`')
j=lib.index('pub(crate) fn set_face_pcurves')
block=lib[i:j]
marker='/// ↔️ Exact p-curve for a `Curve3::Circle` lying in a `Surface::Plane`'
k=block.index(marker)
head=block[:k].splitlines(keepends=True)
setdoc=''.join(l for l in head if l.startswith('///'))
guard=[l for l in head if l.startswith('// 🚫️async')][0]
body=guard+block[k:]
body=once(body,'pub(crate) fn exact_pcurve(','pub fn exact_pcurve(')
lib=lib[:i]+setdoc+lib[j:]
wr(B+'/📐️exact-pcurves/🦀️.rs','//! 📐️ Closed-form p-curves of the boundaries that blend and offset surgery rebuild.\n\nuse super::*;\n\n'+body.rstrip()+'\n')

b=rd(B+'/🦀️.rs')
b=once(b,'use crate::exact_pcurve;\n','')
b=once(b,'#[path = "🔗️tangent-chain/🦀️.rs"]','#[path = "📐️exact-pcurves/🦀️.rs"]\nmod exact_pcurves;\npub use exact_pcurves::exact_pcurve;\n\n#[path = "🔗️tangent-chain/🦀️.rs"]')
wr(B+'/🦀️.rs',b)

lib=once(lib,'#[path = "../🎨️blend/🦀️.rs"]\npub mod blend;\n','/// 🎨️ Fillet and chamfer, the lower crate of this one.\npub use semio_framework_3d_brep_offset_blend as blend;\n')
lib=once(lib,'/// ↔️ [`ruled_surface_from_curves`], `pub(crate)` so [`crate::blend`]\'s chamfer can reuse the same\n/// straight-ruling construction between its two tangent-line boundaries.\n','')
lib=once(lib,'[`semio_framework_3d_brep_validation::validate_body`]\n/// reports','`validate_body`\n/// reports')
lib=once(lib,'use semio_framework_3d_brep_intersect::{intersect_surface_surface, IntCurve};\n','use semio_framework_3d_brep_intersect::{intersect_surface_surface, IntCurve};\nuse semio_framework_3d_brep_offset_blend::exact_pcurve;\n')
wr(O+'/🦀️.rs',lib)

pk=rd(O+'/📦️packages/🦀️rust/Cargo.toml')
deps=['diagnostic','3d-brep-vector','3d-brep-tolerance','3d-brep-surface','3d-brep-curve','3d-brep-representation','3d-brep-construction']
low=pk[:pk.index('[dependencies]')]
low=once(low,'workspace = "../../../../../../.."','workspace = "../../../../../../.."')
low=once(low,'name = "semio-framework-3d-brep-offset"','name = "semio-framework-3d-brep-offset-blend"')
low=re.sub(r'description = "[^"]*"','description = "Exact analytic fillet and chamfer of the 3D kernel, with their job"',low)
w=lambda l:''.join('semio-framework-%s.workspace = true\n'%d for d in l)
low+='[dependencies]\n'+w(deps)+'\n[dev-dependencies]\n'+w(['3d-brep-queries','3d-brep-validation','async-macros'])
wr(B+'/📦️packages/🦀️rust/Cargo.toml',low)

pk=once(pk,'Offset, shell, thicken, draft and blend (fillet and chamfer) operations of the 3D kernel, with their jobs','Offset, shell, thicken and draft operations of the 3D kernel, with their jobs; re-exports fillet and chamfer')
pk=once(pk,'semio-framework-3d-brep-tessellation.workspace = true\n','')
pk=once(pk,'semio-framework-3d-brep-validation.workspace = true\n','')
pk=once(pk,'semio-framework-3d-brep-queries.workspace = true\n','')
pk=once(pk,'semio-framework-3d-brep-construction.workspace = true\n','semio-framework-3d-brep-construction.workspace = true\nsemio-framework-3d-brep-offset-blend.workspace = true\n')
pk=once(pk,'semio-framework-3d-brep-analysis.workspace = true\n','semio-framework-3d-brep-queries.workspace = true\n')
pk=once(pk,'serde.workspace = true\n','')
pk=once(pk,'semio-framework-trace.workspace = true\n','')
wr(O+'/📦️packages/🦀️rust/Cargo.toml',pk)
