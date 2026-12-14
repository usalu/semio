"""🧵 Prepare a read-only staged-source reexport patch."""
import difflib, hashlib
from pathlib import Path
stage = Path("/Users/ueli/.lv/o/3f08/st-agent-765fce")
rel = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🦀️.rs")
source = (stage / rel).read_text()
line = '#[path="📝️text/🦀️.rs"]\n'
if source.count(line) != 1 or "semio_os_store_canonical_json::batch_digest" in source:
    raise SystemExit("Stage source differs from expected base")
changed = source.replace(line, 'pub use semio_os_store_canonical_json::batch_digest;\n' + line, 1)
path = Path(__file__).parent / "source-operation-wire-1836.patch"
path.write_text("".join(difflib.unified_diff(source.splitlines(keepends=True), changed.splitlines(keepends=True), fromfile=f"a/{rel}", tofile=f"b/{rel}")))
print("stage-base-sha256", hashlib.sha256(source.encode()).hexdigest())
print("candidate-sha256", hashlib.sha256(changed.encode()).hexdigest())
print("patch", path)
