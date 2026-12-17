from pathlib import Path
import difflib
root=Path(__file__).resolve().parents[7]
ticket=Path(__file__).parent
name="🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🦀️.rs"
p=root/name
source=p.read_text(); marker="/// ⛽️ Records the honest work of one action"
assert source.count(marker)==1
candidate=source.replace(marker,(ticket/"image-decode-bounded-turn-dec13.rs").read_text()+"\n"+marker,1)
(ticket/"image-decode-bounded-turn-dec13.guarded.patch").write_text("".join(difflib.unified_diff(source.splitlines(True),candidate.splitlines(True),fromfile="a/"+name,tofile="b/"+name)))
(ticket/"🗑️generated/image-decode-bounded-turn-dec13.rs").write_text(candidate)
print("guarded",name)
