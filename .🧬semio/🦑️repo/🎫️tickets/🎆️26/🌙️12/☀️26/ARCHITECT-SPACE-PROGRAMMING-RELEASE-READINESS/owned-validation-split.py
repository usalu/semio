from pathlib import Path
import tomllib,re,os
base=Path.cwd();manifest=next(x for x in Path("✏️s").rglob("Cargo.toml") if 'name = "semio-s-artifact-architect-program-validation"' in x.read_text());w=(manifest.parent/tomllib.loads(manifest.read_text())["package"]["workspace"]).resolve();root=manifest.parents[2];source=root/"🦀️.rs";original=source.read_text();new=original;pieces=[]
def cut(start,end,public=False):
 global new
 a=new.index(start);b=new.index(end,a);text=new[a:b];new=new[:a]+new[b:]
 if public:text=text.replace("pub(crate) fn duplicate_id_pieces", "pub fn duplicate_id_pieces").replace("pub(crate) fn missing_ref_pieces", "pub fn missing_ref_pieces").replace("fn genesis_schema_pieces", "pub fn genesis_schema_pieces").replace("fn genesis_title_message", "pub fn genesis_title_message").replace("fn requirement_orphan_pieces", "pub fn requirement_orphan_pieces")
 pieces.append(text)
cut("fn genesis_schema_pieces","/// 🗂️ Reference membership",True)
cut("/// 🧭️ Walks entity identities","/// 🧭️ Incrementally checks genesis",True)
cut("/// 🧩️ Borrows the exact localized missing-reference message","fn missing_ref(",True)
cut("fn requirement_orphan_pieces","/// 🧭️ Incrementally traverses requirement diagnostics",True)
old='pub use semio_s_artifact_architect_program_validation_arena::*;\n\n\n#[path = "🧱️validation-owned-index/🦀️.rs"]\nmod validation_owned_index;\npub use validation_owned_index::*;'
assert old in new;new=new.replace(old,'pub use semio_s_artifact_architect_program_validation_owned::*;',1)
name="semio-s-artifact-architect-program-validation-owned";pkg=root/"🧱️validation-owned-index"/"📦️packages"/"🦀️rust";package=pkg/"Cargo.toml";foundation=root/"foundation.rs";assert not package.exists() and not foundation.exists()
header='//! 🧭️ Source-bound validation ownership and funded index.\nuse crate::standards::v1::subsets::any::schema::kernel::{EntityId,ProgramDiagnostic};\nuse crate::standards::v1::subsets::any::schema::snapshot::{ProgramSnapshot,ARCHITECT_PROGRAM_SCHEMA};\npub use semio_s_artifact_architect_program_validation_arena::*;\n#[path = "🧱️validation-owned-index/🦀️.rs"]\nmod validation_owned_index;\npub use validation_owned_index::*;\n'
foundation_text=header+"\n".join(pieces)
wrapper=(manifest.parent/"🦀️.rs").read_text().replace('#[path = "../../🦀️.rs"]','#[path = "../../../foundation.rs"]')
# The owned package lives one directory below the facade package.
orig=manifest.read_text();model=tomllib.loads(orig);assert name not in orig
package_lines=['[package]','workspace = "'+os.path.relpath(w,pkg.resolve())+'"','name = "'+name+'"','version.workspace = true','edition.workspace = true','rust-version.workspace = true','description = "Source-bound validation index and diagnostic producers"','','[package.metadata.semio]','role = "library"','','[lints]','workspace = true','','[lib]','path = "🦀️.rs"','','[dependencies]']
for dep,spec in model['dependencies'].items():
 if dep in ('semio-s-artifact-architect-program-adjacency','semio-os-kernel'):continue
 if isinstance(spec,dict) and 'path' in spec:package_lines.append(dep+' = { path = "'+os.path.relpath((manifest.parent/spec['path']).resolve(),pkg.resolve())+'" }')
 else:package_lines.append(dep+'.workspace = true')
package_lines+=['','[features]','test-support = ["semio-s-artifact-architect-program-registers/test-support", "semio-s-artifact-architect-program-snapshot/test-support", "semio-s-artifact-architect-program-tests/test-support"]','','[dev-dependencies]']
for dep in ['semio-s-artifact-architect-program-registers','semio-s-artifact-architect-program-snapshot','semio-s-artifact-architect-program-tests']:
 spec=model['dev-dependencies'][dep];package_lines.append(dep+' = { path = "'+os.path.relpath((manifest.parent/spec['path']).resolve(),pkg.resolve())+'", features = ["test-support"] }')
package_lines+=['serde_json.workspace = true','semio-framework-job = { workspace = true, features = ["testkit"] }',''];manifest_text="\n".join(package_lines);tomllib.loads(manifest_text)
ws=w/"Cargo.toml";wt=ws.read_text();om='    "'+str(manifest.parent.resolve().relative_to(w))+'",';nm='    "'+str(pkg.resolve().relative_to(w))+'",';assert om in wt and nm not in wt
locks=[]
for x in [base/"✏️s/Cargo.lock",base/"✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock",w/"Cargo.lock"]:
 t=x.read_text();d=tomllib.loads(t);row=next(y for y in d["package"] if y["name"]=="semio-s-artifact-architect-program-validation");names={y['name'] for y in d['package']};assert name not in names
 deps=[v for v in row['dependencies'] if v.split()[0] in model['dependencies'] and v.split()[0] not in ('semio-s-artifact-architect-program-adjacency','semio-os-kernel')]
 if x==w/"Cargo.lock":deps.append(next(v for v in row['dependencies'] if v.split()[0]=='serde_json'))
 assert {'semio-framework-value','semio-framework-job','semio-s-artifact-architect-program-validation-arena'} <= {v.split()[0] for v in deps}
 hits=list(re.finditer(r'(?ms)^\[\[package\]\]\nname = "semio-s-artifact-architect-program-validation"\n.*?(?=^\[\[package\]\]|\Z)',t));assert len(hits)==1;oldrow=hits[0].group();changed=oldrow.replace('dependencies = [\n','dependencies = [\n "'+name+'",\n',1);fresh='[[package]]\nname = "'+name+'"\nversion = "'+row['version']+'"\ndependencies = [\n'+''.join(' "'+v+'",\n' for v in sorted(deps))+']\n\n';out=t[:hits[0].start()]+changed+fresh+t[hits[0].end():];tomllib.loads(out);locks.append((x,t,out))
assert source.read_text()==original and manifest.read_text()==orig and ws.read_text()==wt and all(x.read_text()==t for x,t,_ in locks)
pkg.mkdir(parents=True,exist_ok=True);package.write_text(manifest_text);(pkg/"🦀️.rs").write_text(wrapper);foundation.write_text(foundation_text);source.write_text(new);manifest.write_text(orig.replace('[dependencies]','[dependencies]\n'+name+' = { path = "../../🧱️validation-owned-index/📦️packages/🦀️rust" }',1));ws.write_text(wt.replace(om,om+'\n'+nm,1))
for x,_,out in locks:x.write_text(out)
print("split",len(locks),"locks",pkg)
