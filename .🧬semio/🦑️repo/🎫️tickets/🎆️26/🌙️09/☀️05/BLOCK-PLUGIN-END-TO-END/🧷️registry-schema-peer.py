import importlib.util
import json
import sys
from hashlib import sha256
from pathlib import Path

base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability"
parent = f"{base}/🟦️.ts"
target = f"{base}/🧬️schema/🔣️.json"
helper = Path(__file__).with_name("🧷️restore-source-imports.py")
spec = importlib.util.spec_from_file_location("peer_recovery", helper)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
live = Path(parent).read_bytes()
rows = module.read_peer(sys.argv[1], [parent, target])
for path in [parent, target]:
    value = rows.get(path)
    print(path, "missing" if value is None else f"bytes={len(value)} sha256={sha256(value).hexdigest()} live_match={Path(path).exists() and Path(path).read_bytes() == value}")
if rows.get(parent) == live and target in rows:
    value = rows[target]
    print("schema title", json.loads(value).get("title"))
    if sys.argv[2:] == ["restore"]:
        if Path(parent).read_bytes() != live:
            raise SystemExit("live importer changed")
        file = Path(target)
        file.parent.mkdir(parents=True, exist_ok=True)
        try:
            with file.open("xb") as output:
                output.write(value)
        except FileExistsError:
            if file.is_symlink() or file.read_bytes() != value:
                raise
        print("restored matching schema")
