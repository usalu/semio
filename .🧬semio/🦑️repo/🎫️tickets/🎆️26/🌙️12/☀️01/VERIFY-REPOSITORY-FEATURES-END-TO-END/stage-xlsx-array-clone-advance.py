"""🧩 Stage the original clone advance coordinator with its two prerequisite drafts."""
from pathlib import Path
import sys
ticket = Path(__file__).resolve().parent
paths = list(Path.cwd().glob("✏️s/**/📕️xlsx/**/🧬️mutations/🧭️canonical-edit/🦀️.rs"))
assert len(paths) == 1
text = paths[0].read_text()
anchor = "/// 🚦️ Selects forward planning or an exact undo for array creation."
assert text.count(anchor) == 1
names = ("xlsx-array-original-projection.rs", "xlsx-array-original-clone.rs", "xlsx-array-clone-advance.rs")
staged = text.replace(anchor, "\n".join((ticket / name).read_text() for name in names) + anchor, 1)
if len(sys.argv) > 1:
    Path(sys.argv[1]).write_text(staged)
else:
    print("unique coordinated clone anchor verified")
