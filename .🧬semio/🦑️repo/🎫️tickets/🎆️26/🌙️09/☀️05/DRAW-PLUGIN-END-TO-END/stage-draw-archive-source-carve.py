from pathlib import Path
import difflib,re,sys

ticket=Path(__file__).parent.resolve()
helper=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(helper[helper.index("def changed_files(patch):"):helper.index("for patch in patches:")],scope)
for path in sys.argv[2:]:
    scope["changed_files"](Path(path).read_text())

plugin=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
document=plugin/"🗃️document"
host=plugin/"🌐host"
changes={}
base=scope["staged"]

def current(path):
    resolved=path.resolve()
    return base.get(resolved) if resolved in base else path.read_text()

def edit(path, old, updated):
    original,s=changes.get(path,(current(path),current(path)))
    if s.count(old)!=1:
        raise ValueError(f"{path}: missing or duplicate source anchor {old[:120]}")
    changes[path]=(original,s.replace(old,updated,1))

doc_entry=document/"🦀️.rs"
modules=re.findall(r'(?m)^#\[path\s*=\s*"([^"]+)"\]\npub mod (archive_(?:root_(?:index|visit)|export_(?:owner|roster)|plan(?:_(?:emitter|preparation|request))?|blob_(?:request|response|page_read|root_read))|snapshot_raster_plan);\n',current(doc_entry))
if len(modules)<12:
    raise ValueError(f"Only {len(modules)} of the staged document blob modules were found")
for file,module in modules:
    text=current(doc_entry)
    declaration=re.search(r'(?m)^#\[path\s*=\s*"'+re.escape(file)+r'"\]\npub mod '+re.escape(module)+r';\n',text)
    edit(doc_entry,declaration[0],"")
    p=document/file
    old=s=current(p)
    s=s.replace("use semio_plugin_decl_app::Host;", "use crate::Host;")
    s=s.replace("use semio_plugin_decl_app::{ActivationLease,Host};", "use crate::{Host,requests::ActivationLease};")
    s=s.replace("use semio_plugin_decl_app::ActivationLease;", "use crate::requests::ActivationLease;")
    s=s.replace("use semio_plugin_decl_app::{RequestCancellationIdentity,Host,OwnedRequestRefusal,SharedRequestReceiver};", "use crate::{Host,requests::{RequestCancellationIdentity,OwnedRequestRefusal,SharedRequestReceiver}};")
    s=s.replace("use crate::protocol;", "use semio_os_kernel as protocol;")
    s=re.sub(r'use crate::\{(archive_blob_[^\n]*),protocol\};',r'use super::{\1};\nuse semio_os_kernel as protocol;',s)
    if old!=s:
        changes[p]=(old,s)
items="".join(f'#[path = "{file}"]\npub mod {module};\n' for file,module in modules)
entry=document/"📦️blob-owners.rs"
if entry.exists():
    raise ValueError("Already defined document blob host")
changes[entry]=("","//! 📦️ Original-effect owners for authenticated document blob pages and their receipts.\n"+items)
p=host/"🦀️.rs"
anchor="pub mod requests;\n"
edit(p,anchor,anchor+'#[path = "../🗃️document/📦️blob-owners.rs"]\npub mod document_blob;\n')
p=plugin/"📜️declaration/🧩️app/🦀️.rs"
source=current(p)
anchor=next(line for line in source.splitlines(keepends=True) if "pub use semio_plugin_actor_host" in line)
edit(p,anchor,anchor+"pub use semio_plugin_actor_host::document_blob;\n")
p=doc_entry
anchor="extern crate semio_os_kernel as protocol;\n"
edit(p,anchor,anchor+"pub use semio_plugin_decl_app::document_blob::{\n"+"".join(f"    {module},\n" for _,module in modules)+"};\n")
out=Path(sys.argv[1])
out.write_text("".join("".join(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile=f"a/{path}",tofile=f"b/{path}")) for path,(old,new) in changes.items()))
print(out)
