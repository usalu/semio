from pathlib import Path
import re

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️reference-work") / "🦀️.rs"
mounts = dict(re.findall(r'#\[path = "([^"]+)"\]\s*pub mod ([^;]+);', root.read_text(encoding="utf-8")))
missing = sorted(path for path in mounts if not (root.parent / path).is_file())
assert not missing, f"declared files unavailable: {missing}"
assert {"cache-mutation.rs", "cell-revision.rs", "range-destination.rs", "selected-formula-observation.rs"} <= mounts.keys()
print(f"{len(mounts)} mounted reference-work module files exist")
