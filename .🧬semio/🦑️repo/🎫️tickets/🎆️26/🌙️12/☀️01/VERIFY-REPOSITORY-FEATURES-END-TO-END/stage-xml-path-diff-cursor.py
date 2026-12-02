"""🧩 Stage the retained XML path cursor against a unique live-source anchor."""
from pathlib import Path
import sys

ticket = Path(__file__).resolve().parent
root = Path.cwd()
source = next(root.glob("✏️s/**/📰️xml/**/🧬️schema/🔺️diff/🦀️.rs"))
anchor = "/// 🧭️ Lowers a `leaf` diff targeting the node addressed by `path`"
text = source.read_text()
assert text.count(anchor) == 1, "live XML diff anchor changed"
staged = text.replace(anchor, (ticket / "xml-path-diff-cursor.rs").read_text() + anchor, 1)
if len(sys.argv) == 2:
    Path(sys.argv[1]).write_text(staged)
else:
    print("unique XML diff anchor verified")
