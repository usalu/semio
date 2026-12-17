from pathlib import Path
import difflib
p=Path(__file__).parent
f=Path("🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/📦️document/🦀️.rs")
before=f.read_text();assert "pub struct BoundPackDocument" not in before
after=before+"\n"+(p/"pack-bound-owner.rs").read_text()
patch="".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(f),tofile="b/"+str(f)))
r=f.parent.parent/"🦀️.rs";root=r.read_text();needle="pub use document::{RetainedDocumentDriver,INTRINSIC_SCHEMA_GRAPH};";assert root.count(needle)==1;changed=root.replace(needle,"pub use document::{BoundPackDocument,RetainedDocumentDriver,INTRINSIC_SCHEMA_GRAPH};",1);patch+="".join(difflib.unified_diff(root.splitlines(keepends=True),changed.splitlines(keepends=True),fromfile="a/"+str(r),tofile="b/"+str(r)));(p/"pack-bound-owner.DRAFT.patch").write_text(patch)
