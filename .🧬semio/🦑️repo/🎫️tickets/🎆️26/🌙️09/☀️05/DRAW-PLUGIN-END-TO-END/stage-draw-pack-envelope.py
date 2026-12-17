from pathlib import Path
import difflib
p=Path(__file__).parent
f=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🦀️.rs")
before=f.read_text();needle="/// 📦️ Encodes a `DrawingSnapshot` to its binary pack form.\n";assert before.count(needle)==1
after=before.replace(needle,(p/"draw-borrow-pack-envelope.rs").read_text()+"\n"+needle,1)
(p/"draw-pack-envelope-borrow.DRAFT.patch").write_text("".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(f),tofile="b/"+str(f))))
