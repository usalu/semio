"""🧩 Stage the owned anchor cursor at the live cell-nodes seam."""
from pathlib import Path
import sys
ticket = Path(__file__).resolve().parent
matches = list(Path.cwd().glob("✏️s/**/📕️xlsx/**/💡️inferences/🧮️cell-nodes/🦀️.rs"))
assert len(matches) == 1, "cell-nodes source must be unique"
source = matches[0].read_text()
anchor = "/// 🧩️ The cell element a brand-new cell named `cell_name` holding `value` at `reference` is."
assert source.count(anchor) == 1, "new_cell anchor changed"
staged = source.replace(anchor, (ticket / "xlsx-array-anchor-cursor.rs").read_text() + anchor, 1)
if len(sys.argv) > 1:
    Path(sys.argv[1]).write_text(staged)
else:
    print("unique cell-nodes anchor verified")
