import hashlib, json
from pathlib import Path
namespace = "semio.cargo.unit-cache/v4"
rows = []
for digest in ("a" * 64, "b" * 64):
    identity = ["toolchain", ["--crate-name=paged_list", "--crate-type=lib", "--emit=dep-info,metadata,link", "--extern", "contract"], ["same"], [["contract", digest]]]
    compact = lambda x: json.dumps(x, separators=(",", ":"), ensure_ascii=False)
    metadata = hashlib.sha256(compact([namespace, "metadata", compact(identity)]).encode()).hexdigest()[:16]
    rows.append({"digest": digest, "metadata": metadata})
Path(__file__).with_name("unit-slot-context-cases-dec13.json").write_text(json.dumps({"namespace": namespace, "cases": rows}, indent=2) + "\n")
assert rows[0]["metadata"] != rows[1]["metadata"]
print("2 independent SHA-256 slot vectors")
