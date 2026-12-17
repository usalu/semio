from pathlib import Path
import hashlib
import json

root = Path(__file__).parent
stage = root / "🗑️generated" / "ingress-payload-close"
base = (stage / "smoke.rs").read_bytes()
test = (root / "native-packet-interrupted-close-smoke.inc").read_bytes()
candidate = base + test
(stage / "packet-close-smoke.rs").write_bytes(candidate)
manifest = {"path": "🧪️tests/smoke.rs", "preimage": hashlib.sha256(base).hexdigest(),
            "candidate": hashlib.sha256(candidate).hexdigest(),
            "target": "borrowed_native_packet", "case": "original_packet_cancellation_returns_each_quoted_owner"}
(stage / "packet-close-smoke.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
print(manifest)
