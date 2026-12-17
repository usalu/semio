import difflib,hashlib,json,os,pathlib
root=pathlib.Path('.').resolve()
ticket=pathlib.Path(__file__).parent
out=ticket/'🗑️generated'/'array-work-cut'
out.mkdir(parents=True,exist_ok=True)
xlsx=pathlib.Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx')
base=xlsx/'🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base'
ed=base/'✏️editor'
leaf=ed/'🧮️array-work'
source=['array-command-job.rs','array-creation-work.rs','array-anchor-work.rs']
def read(p):return p.read_text()
def replace_one(s,old,new):
 if s.count(old)!=1:raise RuntimeError('preimage not unique '+old[:100])
 return s.replace(old,new,1)
def patch(p,before,after):
 a='/dev/null' if before is None else 'a/'+p.as_posix()
 b='/dev/null' if after is None else 'b/'+p.as_posix()
 return ''.join(difflib.unified_diff([] if before is None else before.splitlines(True),[] if after is None else after.splitlines(True),fromfile=a,tofile=b,n=3))
files={};base_editor=ed/'🦀️.rs';original=read(base_editor);updated=original
for n in source:
 module=n[:-3].replace('-','_')
 updated=replace_one(updated,f'#[path = "{n}"]\npub mod {module};',f'pub use semio_s_artifact_stdio_xlsx_base_array_work::{module};')
updated=replace_one(updated,'use semio_s_artifact_stdio_xlsx_base_commands::array_creation_wire;\n','')
updated=replace_one(updated,'use semio_s_artifact_stdio_xlsx_base_reference_work::array_range_cache;\n','')
start=updated.index('fn xlsx_array_create_fault(');end=updated.index('/// 🧮️ Validates array authoring fields',start)
faults=updated[start:end]
for name in ['xlsx_array_create_range_fault','xlsx_array_create_formula_fault','xlsx_array_create_unavailable_fault']:
 faults=replace_one(faults,'fn '+name+'(', 'pub fn '+name+'(')
updated=updated[:start]+'use semio_s_artifact_stdio_xlsx_base_array_work::{xlsx_array_create_range_fault, xlsx_array_create_formula_fault, xlsx_array_create_unavailable_fault};\n\n'+updated[end:]
files[base_editor]=(original,updated)
files[leaf/'faults.rs']=(None,'//! 🧮 Shared array creation faults.\nuse semio_plugin::Fault;\nuse semio_ui_locale::Locale;\n\n'+faults)
lib='''//! 🧮 Retained array creation and original worksheet work.
extern crate semio_os_kernel as protocol;
pub use semio_s_artifact_stdio_xlsx_base_commands::array_creation_wire;
pub use semio_s_artifact_stdio_xlsx_base_reference_work::{array_anchor_revision,array_creation_publication,array_range_cache};
mod faults;
pub use faults::{xlsx_array_create_range_fault,xlsx_array_create_formula_fault,xlsx_array_create_unavailable_fault};
#[path = "array-command-job.rs"]
pub mod array_command_job;
#[path = "array-creation-work.rs"]
pub mod array_creation_work;
#[path = "array-anchor-work.rs"]
pub mod array_anchor_work;
'''
files[leaf/'🦀️.rs']=(None,lib)
for n in source:
 s=read(ed/n);files[ed/n]=(s,None);files[leaf/n]=(None,s)
manifest=leaf/'📦️packages/🦀️rust/Cargo.toml'
ui=pathlib.Path('🧰️framework/🔨️modules/🖱️ui/🌐️locale/📦️packages/🦀️rust')
value=pathlib.Path('🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust')
def relative(target):return os.path.relpath(target,manifest.parent)
manifest_text=f'''[package]
workspace = "../../../../../../../.."
name = "semio-s-artifact-stdio-xlsx-base-array-work"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "🧮 Original-source array creation work."

[package.metadata.semio]
role = "artifact"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-value = {{ path = "{relative(value)}" }}
semio-os-kernel = {{ workspace = true }}
semio-plugin = {{ workspace = true }}
semio-ui-locale = {{ path = "{relative(ui)}" }}
semio-s-artifact-stdio-contract = {{ workspace = true }}
semio-s-artifact-stdio-xlsx-base-commands = {{ path = "../../../🎮️commands/📦️packages/🦀️rust" }}
semio-s-artifact-stdio-xlsx-base-reference-work = {{ path = "../../../🧮️reference-work/📦️packages/🦀️rust" }}
semio-s-artifact-stdio-xlsx-base-model = {{ workspace = true }}
semio-s-artifact-stdio-xlsx-base-mutations = {{ workspace = true }}
'''
files[manifest]=(None,manifest_text)
basem=base/'📦️packages/🦀️rust/Cargo.toml';old=read(basem)
new=replace_one(old,'[dependencies]\n','[dependencies]\nsemio-s-artifact-stdio-xlsx-base-array-work = { path = "../../✏️editor/🧮️array-work/📦️packages/🦀️rust" }\n')
files[basem]=(old,new)
workspace=xlsx/'Cargo.toml';old=read(workspace)
marker='    "🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️reference-work/📦️packages/🦀️rust",\n'
new=replace_one(old,marker,'    "🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️array-work/📦️packages/🦀️rust",\n'+marker)
files[workspace]=(old,new)
for target in [value,ui,ed/'🎮️commands/📦️packages/🦀️rust',ed/'🧮️reference-work/📦️packages/🦀️rust']:
 if not (target/'Cargo.toml').is_file():raise RuntimeError('dependency absent '+str(target))
assert manifest_text.count("[dependencies]")==1 and new.count("[workspace]")==1
assert all(len(os.fsencode(str(root/p)))<=256 for p,(a,b) in files.items() if b is not None)
patch_text=''.join(patch(p,a,b) for p,(a,b) in files.items())
preimages={str(p):hashlib.sha256(a.encode()).hexdigest() for p,(a,b) in files.items() if a is not None}
if (out/'source.patch').read_text()!=patch_text or json.loads((out/'preimages.sha256.json').read_text())!=preimages:
 raise RuntimeError('tested candidate or exact preimages changed')
def put_blob(value):
 if value is None:return None
 raw=value.encode(); digest=hashlib.sha256(raw).hexdigest(); dest=out/digest
 if dest.exists() and dest.read_bytes()!=raw:raise RuntimeError('blob collision')
 dest.write_bytes(raw)
 return digest
paths={str(p):{'base':put_blob(a),'candidate':put_blob(b)} for p,(a,b) in files.items()}
(out/'paths.json').write_text(json.dumps(paths,ensure_ascii=False,indent=2))
newfiles=[(p,b)for p,(a,b)in files.items() if a is None and p.suffix=='.rs']
stats={'newRustFiles':len(newfiles),'newRustBytes':sum(len(v.encode()) for _,v in newfiles),'newActiveLines':sum(sum(1 for line in v.splitlines() if line.strip() and not line.lstrip().startswith('//')) for _,v in newfiles),'movedRustBytes':sum(len(files[ed/n][0].encode()) for n in source),'patchFiles':len(files),'maxPathBytes':max(len(os.fsencode(str(root/p))) for p,(_,b)in files.items() if b is not None)}
(out/'source-law.json').write_text(json.dumps(stats,indent=2))
print(json.dumps(stats))
