"""🧩 Stage the array insertion leaf at the unique canonical-edit seam."""
from pathlib import Path
import sys
ticket = Path(__file__).resolve().parent
matches = list(Path.cwd().glob("✏️s/**/📕️xlsx/**/🧬️mutations/🧭️canonical-edit/🦀️.rs"))
assert len(matches) == 1
text = matches[0].read_text()
anchor = "struct CellInsertion { diff: XlsxDiff, after: Option<XmlNode>, created: Option<cell_address::XlsxCellAddress>, keep_row: bool }"
assert text.count(anchor) == 1
staged = text.replace(anchor, (ticket / "xlsx-array-insertion-leaf.rs").read_text() + anchor, 1)
if len(sys.argv) > 1:
    Path(sys.argv[1]).write_text(staged)
else:
    print("unique canonical insertion anchor verified")
