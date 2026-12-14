import json, sqlite3
from pathlib import Path
root = Path.cwd()
base = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
window = (base / "🪟️window/🦀️.rs").read_text()
facade = (base / "🦀️.rs").read_text()
assert "pub const PAGED_TEXT_CARRIER_LEAF_BYTES: usize = (UI_TEXT_MAX_BYTES - 3) * (1 + UI_FIXED_LIST_ITEMS);" in window
assert "div_ceil(PAGED_TEXT_CARRIER_LEAF_BYTES)" in window
assert "pub use semio_plugin_window_transient::PAGED_TEXT_CARRIER_LEAF_BYTES;" in facade
schema = json.loads((root / "🧰️framework/🔨️modules/🖱️ui/🧬️contract/📏️budget/🧬️schema/🔣️.json").read_text())
fixture = json.loads((base / "🪟️window/🧪️tests/🚚️scene-resources/carrier-width.json").read_text())
t, n = schema["const"]["textMaxBytes"], schema["const"]["fixedListItems"]
db = sqlite3.connect(":memory:")
width = db.execute("select (? - 3) * (1 + ?)", (t,n)).fetchone()[0]
for case in fixture["cases"]:
 unit = case["unit"]; source = unit * (width * case["leaves"] // len(unit.encode()) + 1); data = source.encode(); chunks=[]; pos=0
 while pos < len(data):
  end = min(pos+t, len(data))
  while end > pos and end < len(data) and data[end] & 192 == 128: end -= 1
  chunks.append(data[pos:end]); pos=end
 leaves = (len(chunks)+n)//(n+1)
 bound = db.execute("select max(1, (? + ? - 1) / ?)", (len(data),width,width)).fetchone()[0]
 assert b"".join(chunks).decode() == source and leaves <= bound
print("SQLite width / UTF-8 packing oracle: 2 cases pass")
