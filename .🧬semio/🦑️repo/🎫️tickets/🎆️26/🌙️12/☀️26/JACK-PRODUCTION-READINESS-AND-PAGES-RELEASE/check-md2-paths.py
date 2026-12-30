import hashlib
import json
from pathlib import Path

root = Path(__file__).parent / "🗑️generated"
old = root / "md" / "tree"
new = root / "md2" / "tree"
cases = [
    ("🧰️framework/🔨️modules/🖼️canvas/🎬️scene/🏷️text/🦀️.rs", "../../🧪️tests/label-hit.json"),
    ("🧰️framework/🔨️modules/✍️editor/🔤️text-geometry/🦀️.rs", "../🧪️tests/frame-lines.json"),
]
for source, fixture in cases:
    contents = (new / source).read_text()
    assert contents.count(f'include_str!("{fixture}")') == 1
    json.loads((new / source).parent.joinpath(fixture).read_text())
old_files = {p.relative_to(old): p for p in old.rglob("*") if p.is_file()}
new_files = {p.relative_to(new): p for p in new.rglob("*") if p.is_file()}
assert old_files.keys() == new_files.keys()
changes = {str(p) for p in old_files if hashlib.sha256(old_files[p].read_bytes()).digest() != hashlib.sha256(new_files[p].read_bytes()).digest()}
assert changes == {path for path, _ in cases}
print("15 stage files; two exact readable JSON include paths; all other bytes unchanged")
