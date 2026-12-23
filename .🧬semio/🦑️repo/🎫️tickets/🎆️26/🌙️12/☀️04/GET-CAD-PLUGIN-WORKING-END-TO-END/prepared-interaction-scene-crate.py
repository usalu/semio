import os,re,sys
R=sys.argv[1]
CAD=R+"/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad"
ED="🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction"
E=CAD+"/"+ED
out={}
def read(p): return out[p] if p in out else open(p,encoding="utf-8").read()
def once(p,old,new):
    s=read(p); assert s.count(old)==1,(p[-60:],old[:80],s.count(old)); out[p]=s.replace(old,new)
lib=read(E+"/🏁️commits/🦀️.rs")
def cut(start,end):
    global lib
    a=lib.index(start); b=lib.index(end,a); part=lib[a:b]; lib=lib[:a]+lib[b:]; return part
helpers=cut("/// 📍️ A point as its `[x, y, z]` value.","/// 📏️ The shortest length the kernel builds")
distance=cut("/// 📏️ The distance between two points.","/// 🧵️ One run as the curve object")
shared=["wires","scene","operands","results","quantities","refusal","parts","hosts"]
folders={}
for name in shared:
    m=re.search(r'#\[path = "\.\./([^/]+)/🦀️\.rs"\]\npub mod %s;\n'%name,lib); folders[name]=m.group(1); lib=lib[:m.start()]+lib[m.end():]
reexport="pub use semio_s_artifact_cad_cad_interaction_scene::{distance, hosts, operands, parse_vec3, parts, quantities, refusal, results, scene, target_id, vec3_json, wires};\n\n"
lib=lib.replace('#[path = "../〰️curves/🦀️.rs"]',reexport+'#[path = "../〰️curves/🦀️.rs"]',1)
out[E+"/🏁️commits/🦀️.rs"]=lib
base="""//! 🎞️ What the CAD interaction and its commits share: the scene a tool reads, its curves, operands, part bodies and host
//! axes, the objects a commit creates and the words it refuses with.

use semio_framework_value::DslValue;

"""+"".join('#[path = "../%s/🦀️.rs"]\npub mod %s;\n'%(folders[n],n) for n in shared)+"""
pub use refusal::{CommitRefusal, RefusalReason};
pub use results::{CreatedObject, Replacement};
pub use scene::CommitScene;

"""+helpers+distance.rstrip("\n")+"\n"
out[E+"/🎞️commit-scene/🦀️.rs"]=base

h=E+"/🏠️hosts/🦀️.rs"; c=E+"/🏗️construct/🦀️.rs"
s=read(c)
a=s.index("/// ✂️ The local `x` ranges of the mitred ends of a host"); b=s.index("\n}\n",a)+3
mitred=s[a:b].replace("pub(super) fn mitred_ends(","pub fn mitred_ends("); s=s[:a]+s[b:].lstrip("\n")
m=re.search(r"(?:^///[^\n]*\n)*const FLUSH: f64 = 1e-6;\n",s,re.M); flush=m.group().replace("const FLUSH","pub const FLUSH"); s=s[:m.start()]+s[m.end():].lstrip("\n") if True else s
s=s.replace("use super::hosts::host_span;","use super::hosts::{host_span, mitred_ends, FLUSH};")
def used(text,n): return re.search(r"(?<![\w.:])%s\b"%n,"\n".join(l for l in text.split("\n") if not l.startswith(("use ","//")))) is not None
for name in ["HashMap","HashSet"]:
    pass
col=[n for n in ["HashMap","HashSet"] if used(s,n)]
s=re.sub(r"use std::collections::\{[^}]*\};\n",("use std::collections::{%s};\n"%", ".join(col)) if col else "",s)
if not used(s,"SemioBrepSnapshot"): s=s.replace("use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;\n","")
imp=re.search(r"use super::scene::\{([^}]*)\};",s)
names=[n.strip() for n in imp.group(1).split(",") if used(s,n.strip())]
s=s[:imp.start()]+"use super::scene::{%s};"%", ".join(names)+s[imp.end():]
out[c]=s
t=read(h).replace("use super::construct::mitred_ends;\n","")
t=t.replace("use super::scene::{add, rotate, CommitScene, Point};","use super::scene::{add, cross, dot, norm, rotate, sub, unit, CommitScene, Point};")
t=t.replace("/// 📐️ How close an end face",flush+"\n/// 📐️ How close an end face",1)
t=t.replace("/// 🧱️ The own axis of a mitred part",mitred+"\n/// 🧱️ The own axis of a mitred part",1)
out[h]=t
once(E+"/🧊️parts/🦀️.rs","//! @see [`super::construct::parts`]","//! @see [`super::hosts`]")
once(h,"//! @see [`super::construct::hosted`]","//! @see [`super::scene`]")

def deps(files,first):
    text="".join(read(f) for f in files)
    order=[("semio-framework-3d-brep-engine","semio_framework_3d_brep_engine"),("semio-framework-pack-json","semio_framework_pack_json"),("semio-ui-locale","semio_ui_locale"),("semio-framework-value","semio_framework_value::"),("semio-s-artifact-cad-cad-inferences","semio_s_artifact_cad_cad_inferences"),("semio-s-artifact-cad-cad-interaction-scene","semio_s_artifact_cad_cad_interaction_scene"),("semio-s-artifact-cad-cad-interaction-spec","semio_s_artifact_cad_cad_interaction_spec"),("semio-s-artifact-cad-cad-model","semio_s_artifact_cad_cad_model"),("semio-s-artifact-stdio-semio-brep","semio_s_artifact_stdio_semio_brep")]
    return "".join("%s = { workspace = true }\n"%d for d,k in order if k in text)
manifest=read(E+"/🏁️commits/📦️packages/🦀️rust/Cargo.toml"); head=manifest[:manifest.index("[dependencies]")+len("[dependencies]\n")]
cm=[E+"/🏁️commits/🦀️.rs"]+[E+"/%s/🦀️.rs"%f for f in ["〰️curves","🔀️solids","🌀️surfaces","📏️measures","🏗️construct","🔄️transforms"]]
sm=[E+"/🎞️commit-scene/🦀️.rs"]+[E+"/%s/🦀️.rs"%folders[n] for n in shared]
out[E+"/🏁️commits/📦️packages/🦀️rust/Cargo.toml"]=head+deps(cm,0)
out[E+"/🎞️commit-scene/📦️packages/🦀️rust/Cargo.toml"]=head.replace("semio-s-artifact-cad-cad-interaction-commits","semio-s-artifact-cad-cad-interaction-scene").replace("cad interaction commit families","cad interaction scene, operands and refusals")+deps(sm,0)
w=CAD+"/Cargo.toml"
once(w,'    "%s/🏁️commits/📦️packages/🦀️rust",\n'%ED,'    "%s/🏁️commits/📦️packages/🦀️rust",\n    "%s/🎞️commit-scene/📦️packages/🦀️rust",\n'%(ED,ED))
once(w,'path = "%s/🏁️commits/📦️packages/🦀️rust"\n'%ED,'path = "%s/🏁️commits/📦️packages/🦀️rust"\n\n[workspace.dependencies.semio-s-artifact-cad-cad-interaction-scene]\npath = "%s/🎞️commit-scene/📦️packages/🦀️rust"\n'%(ED,ED))
rel="✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/"+ED
entry='''    {
      "name": "semio-s-artifact-cad-cad-interaction-scene",
      "root": "%s/🎞️commit-scene/📦️packages/🦀️rust",
      "manifest": "%s/🎞️commit-scene/📦️packages/🦀️rust/Cargo.toml",
      "packages": []
    },
'''%(rel,rel)
once(R+"/📋️build-owners.json",'    {\n      "name": "semio-s-artifact-cad-cad-interaction-spec",',entry+'    {\n      "name": "semio-s-artifact-cad-cad-interaction-spec",')
for p,s in out.items():
    os.makedirs(os.path.dirname(p),exist_ok=True); open(p,"w",encoding="utf-8").write(s)
