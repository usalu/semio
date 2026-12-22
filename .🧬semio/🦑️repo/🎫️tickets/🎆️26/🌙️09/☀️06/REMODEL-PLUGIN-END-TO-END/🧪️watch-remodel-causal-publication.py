"""Run the finalization probe when the fixed guest has published."""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys
import time

mode = sys.argv[1] if len(sys.argv) > 1 else "probe"
if mode not in ("probe", "serve"):
    raise SystemExit("Expected probe or serve")
module = Path(os.environ["SEMIO_REMODEL_PROBE_PRODUCTS"]) / "modules" / "📸️remodel"
source = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️artifact-editor/🦀️.rs"
digest = hashlib.sha256(Path(source).read_bytes()).hexdigest()
source_receipt = module / "🧾️sources.json"
component_receipt = module / "🧾️receipt.json"
checked = None
until = time.monotonic() + 8 * 60 * 60

while time.monotonic() < until:
    try:
        version = (source_receipt.stat().st_mtime_ns, component_receipt.stat().st_mtime_ns)
        if version != checked:
            proof = json.loads(source_receipt.read_text(encoding="utf-8"))
            component = json.loads(component_receipt.read_text(encoding="utf-8"))
            if proof["sourceTreeDigest"] == component["sourceTreeDigest"] and [source, digest] in proof["rows"]:
                break
            checked = version
    except (OSError, ValueError, KeyError):
        pass
    time.sleep(8)
else:
    raise SystemExit("Managed prototype publication did not include the causal document owner")

print(f"Published Remodel guest {component['wasmSha256']} carries causal owner {digest}.", flush=True)
if mode == "serve":
    raise SystemExit(subprocess.run(["repo", "./📜️script.ts", "dev", "playground", "remodel", "react", "prototype"], check=False).returncode)
probe = Path(__file__).with_name("🧪️browser-remodel-guest-probe.ts")
raise SystemExit(subprocess.run([
    "repo", "capacity", "run", "--memory=768", "--cpu=1", "--jobs=1", "--",
    "repo", "tools", "exec", "--light", "bun", "--",
    str(probe.resolve()), "--managed-prototype", "--editor-orbit-finalize", "--require-causal-owner",
], check=False).returncode)
