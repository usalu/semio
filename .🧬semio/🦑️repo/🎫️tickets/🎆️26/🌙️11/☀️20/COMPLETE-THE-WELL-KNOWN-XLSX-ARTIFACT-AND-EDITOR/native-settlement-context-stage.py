from pathlib import Path
import hashlib
import json

root = Path(__file__).parent
overlay = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
relative = Path("🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs")
base = (overlay / relative).read_bytes()
assert b"pub fn with_native_settlement(" not in base
assert base.count(b"pub fn with_native_retirement_receiving(") == 1
body = (root / "native-settlement-context.inc").read_bytes()
candidate = base + b"\n" + body
out = root / "🗑️generated" / "native-settlement"
(out / "owned-context.rs").write_bytes(candidate)
manifest = {
    "path": str(relative),
    "preimage": hashlib.sha256(base).hexdigest(),
    "candidate": hashlib.sha256(candidate).hexdigest(),
}
(out / "context.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
print(manifest)
