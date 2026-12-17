from pathlib import Path
import difflib
p=Path(__file__).parent
root=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏊️kernel-pool/🦀️.rs")
old=root.read_text()
anchor="extern crate semio_os_kernel as protocol;\n"
assert old.count(anchor)==1
new=old.replace(anchor,anchor+"\n#[path = \"📦️archive-pair.rs\"]\nmod native_archive_pair;\npub use native_archive_pair::{exact_pair as exact_native_archive_pair, NativeArchivePair};\n")
target=root.parent/"📦️archive-pair.rs"
content=(p/"native-archive-pair.rs").read_text()
patch="".join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),fromfile="a/"+str(root),tofile="b/"+str(root)))
patch+="".join(difflib.unified_diff([],content.splitlines(True),fromfile="/dev/null",tofile="b/"+str(target)))
(p/"native-kernel-archive-pair.DRAFT.patch").write_text(patch)
