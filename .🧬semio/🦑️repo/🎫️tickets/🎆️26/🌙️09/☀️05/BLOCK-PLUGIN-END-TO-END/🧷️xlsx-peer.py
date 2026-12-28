import importlib.util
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
rows = module.read_peer(sys.argv[1], [parent, target, library])
for path in [parent, target, library]:
    value = rows.get(path)
    print(path, "missing" if value is None else f"bytes={len(value)} sha256={sha256(value).hexdigest()} live_match={Path(path).exists() and Path(path).read_bytes() == value}")
if target in rows:
    print("manifest:\n" + rows[target].decode("utf8"))
if library in rows:
    print("library:\n" + rows[library].decode("utf8"))
