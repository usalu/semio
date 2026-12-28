import importlib.util
import re
import sys
from hashlib import sha256
from pathlib import Path

base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences"
parent = f"{base}/📦️packages/🦀️rust/Cargo.toml"
target = f"{base}/🧩️worksheet-primitives/📦️packages/🦀️rust/Cargo.toml"
library = f"{base}/🧩️worksheet-primitives/📦️packages/🦀️rust/🦀️.rs"
helper = Path(__file__).with_name("🧷️restore-source-imports.py")
spec = importlib.util.spec_from_file_location("peer_recovery", helper)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
live_parent = Path(parent).read_bytes()
rows = module.read_peer("g1-m08", [parent, target, library])
if rows.get(parent) != live_parent or target not in rows or library not in rows:
    raise SystemExit("peer importer or package cohort mismatch")
root = Path.cwd().resolve()
pending = [library]
visited = set()
while pending:
    current = pending.pop()
    if current in visited:
        continue
    visited.add(current)
    text = rows[current].decode("utf8")
    mounts = [(Path(current).parent / path).resolve().relative_to(root).as_posix() for path in re.findall(r'#\s*\[\s*path\s*=\s*"([^"]+)"\s*\]', text)]
    missing = [path for path in mounts if path not in rows]
    if missing:
        rows.update(module.read_peer("g1-m08", missing))
        absent = [path for path in missing if path not in rows]
        if absent:
            raise SystemExit(f"peer missing mounted sources {absent}")
    pending.extend(mounts)
    unmounted = re.sub(r'#\s*\[\s*path\s*=\s*"[^"]+"\s*\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;', '', text)
    for name in re.findall(r'(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', unmounted):
        print(f"unresolved ordinary module declaration {current}: {name}")
        raise SystemExit(2)
print("cohort", len(rows)-1)
for path, data in rows.items():
    if path == parent:
        continue
    print(path, len(data), sha256(data).hexdigest())
if sys.argv[1:] == ["restore"]:
    if Path(parent).read_bytes() != live_parent:
        raise SystemExit("live importer changed")
    for path, data in rows.items():
        if path == parent:
            continue
        file = Path(path)
        if file.exists() and (file.is_symlink() or file.read_bytes() != data):
            raise SystemExit(f"different concurrent file: {path}")
    for path, data in rows.items():
        if path == parent:
            continue
        file = Path(path)
        if not file.exists():
            file.parent.mkdir(parents=True, exist_ok=True)
            try:
                with file.open("xb") as output:
                    output.write(data)
            except FileExistsError:
                if file.is_symlink() or file.read_bytes() != data:
                    raise
    print("restored coherent cohort")
