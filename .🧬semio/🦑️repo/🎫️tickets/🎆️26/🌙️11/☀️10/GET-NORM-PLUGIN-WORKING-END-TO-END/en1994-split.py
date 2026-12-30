from pathlib import Path
import os
w=Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994")
i=w/"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences"
c=i/"🧮️compliance"
p=c/"🦀️.rs"
s=p.read_text()
a=s.index("pub(crate) fn lc"); b=s.index("fn push_dual_source_action_check"); x=s.index("pub(crate) fn with_plate_strength"); y=s.index("fn assemble",x)
helpers=(s[a:b]+s[x:y]).replace("pub(crate)","pub")
imports="\n".join(line.replace("use ","pub use ",1) for line in s.splitlines() if line.startswith("use "))
shared=c/"🤝️shared"; fire=c/"🔥️fire-and-bridge"
(shared/"📦️packages/🦀️rust").mkdir(parents=True,exist_ok=True); (fire/"📦️packages/🦀️rust").mkdir(parents=True,exist_ok=True)
(shared/"🦀️.rs").write_text("//! 🤝️ Shared EN 1994 compliance calculation helpers.\n"+imports+"\n#[path = \"../📥️inputs/🦀️.rs\"] pub mod inputs;\n#[path = \"../🚧️model-limits/🦀️.rs\"] pub mod model_limits;\n#[path = \"../🏛️columns/🦀️.rs\"] pub mod columns;\n"+helpers)
for q in [c/"📥️inputs/🦀️.rs",c/"🚧️model-limits/🦀️.rs",c/"🏛️columns/🦀️.rs"]:
 q.write_text(q.read_text().replace("pub(crate)","pub"))
f=fire/"🦀️.rs";f.write_text(f.read_text().replace("use super::*;","use semio_s_artifact_norm_en1994_compliance_shared::*;",1).replace("pub(crate) fn evaluate_fire","pub fn evaluate_fire").replace("pub(crate) fn evaluate_bridge","pub fn evaluate_bridge"))
s=s[:x]+s[y:];s=s[:a]+s[b:]
for name,mod in [("📥️inputs","inputs"),("🚧️model-limits","model_limits"),("🏛️columns","columns"),("🔥️fire-and-bridge","fire_and_bridge")]:
 s=s.replace(f"#[path = \"{name}/🦀️.rs\"]\nmod {mod};","")
s=s.replace("pub use inputs::{input_bounds, InputBound};","pub use semio_s_artifact_norm_en1994_compliance_shared::inputs::{input_bounds, InputBound};\nuse semio_s_artifact_norm_en1994_compliance_shared::*;\nuse semio_s_artifact_norm_en1994_compliance_fire as fire_and_bridge;")
p.write_text(s)
base=["semio-s-artifact-norm-en1994-checks","semio-s-artifact-norm-en1994-model","semio-s-plugin-norm-compliance"]
def manifest(path,name,deps):
 text="[package]\nworkspace = \""+os.path.relpath(w,path)+"\"\nname = \""+name+"\"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\n\n[package.metadata.semio]\nrole = \"library\"\n\n[lints]\nworkspace = true\n\n[lib]\npath = \"../../🦀️.rs\"\n\n[dependencies]\n"
 for dep in deps: text+=dep+" = { workspace = true }\n"
 return text
sp=shared/"📦️packages/🦀️rust"; fp=fire/"📦️packages/🦀️rust"
(sp/"Cargo.toml").write_text(manifest(sp,"semio-s-artifact-norm-en1994-compliance-shared",base))
(fp/"Cargo.toml").write_text(manifest(fp,"semio-s-artifact-norm-en1994-compliance-fire",base+["semio-s-artifact-norm-en1994-checks-catalogue-fatigue"])+"semio-s-artifact-norm-en1994-compliance-shared = { path = \""+os.path.relpath(sp,fp)+"\" }\n")
ip=i/"📦️packages/🦀️rust/Cargo.toml"; text=ip.read_text(); mark="[dependencies]\n"; text=text.replace(mark,mark+"semio-s-artifact-norm-en1994-compliance-shared = { path = \""+os.path.relpath(sp,ip.parent)+"\" }\nsemio-s-artifact-norm-en1994-compliance-fire = { path = \""+os.path.relpath(fp,ip.parent)+"\" }\n",1);ip.write_text(text)
wp=w/"Cargo.toml";text=wp.read_text();mark="members = [\n";text=text.replace(mark,mark+"    \""+str(sp.relative_to(w))+"\",\n    \""+str(fp.relative_to(w))+"\",\n",1);wp.write_text(text)
