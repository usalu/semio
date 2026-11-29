"""🔎 Verify both the cancellation codec and the owning guest against the sealed compiler records."""
import json
from pathlib import Path
import sys

generated = Path(__file__).resolve().parent/"🗑️generated"
package = Path(sys.argv[1])
evidence=json.loads((package/"🧾️native-compiler-evidence.json").read_bytes())
seal=json.loads((generated/"compiler-input-seal.json").read_bytes())
assert evidence["sourceSeal"]==seal and not evidence["missing"] and not evidence["conflicts"]
guest={"flow-extension-brep":"📐️brep","flow-extension-math":"🧮️math"}[evidence["pluginId"]]
changes=json.loads((generated/"compiler-protocol-changes.json").read_bytes())
sdk="🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/"
guest_entry=f"✏️s/🔌️plugins/🌊️flow/🧩️extensions/{guest}/🦀️.rs"
required=[p for p in changes if p==guest_entry or p.startswith(sdk) and p.endswith(".rs") and "🧪️tests" not in p]
assert guest_entry in required and any("🛑️cancellation-invoke" in key for key in required)
records={row["path"]:row["sha256"] for row in evidence["compiledInputs"]}
for path in required:
    assert records.get(path)==changes[path],path
print(evidence["pluginId"],len(required),"verified changed compiler inputs",seal["manifestSha256"])
