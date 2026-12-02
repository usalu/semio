"""🧩 Stage the original clone seam alongside its projection draft."""
from pathlib import Path
import sys
ticket = Path(__file__).resolve().parent
paths = list(Path.cwd().glob("✏️s/**/📕️xlsx/**/🧬️mutations/🧭️canonical-edit/🦀️.rs"))
assert len(paths) == 1
text = paths[0].read_text()
anchor = "/// 🚦️ Selects forward planning or an exact undo for array creation."
assert text.count(anchor) == 1
staged = text.replace(anchor, (ticket / "xlsx-array-original-projection.rs").read_text() + "\n" + (ticket / "xlsx-array-original-clone.rs").read_text() + anchor, 1)
if len(sys.argv) > 1:
    Path(sys.argv[1]).write_text(staged)
else:
    print("unique original clone anchor verified")
