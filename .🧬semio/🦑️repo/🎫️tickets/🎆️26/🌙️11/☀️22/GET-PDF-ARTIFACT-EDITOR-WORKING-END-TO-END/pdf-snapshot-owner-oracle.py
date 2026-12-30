import json
from pathlib import Path
import re
import sys
import tomllib

root = Path(sys.argv[1])
case = json.loads(Path(__file__).with_name("pdf-snapshot-owner.cases.json").read_text())
schema, package_root, carrier_root = (root / f for f in (*case["schema"], case["leaf"]))
assert re.search(r"pub struct PdfSnapshot\s*\{", schema.read_text())
assert re.search(r'#\[path = "../../🦀️\.rs"\]\s+pub mod snapshot;', package_root.read_text()), "snapshot-2 must define the record in its own Rust crate"
assert re.search(r'pub use .*schema::snapshot::signature;', schema.read_text()), "signature must be imported from the carrier"
assert "🔏️signature/" in carrier_root.read_text() and '../../../🦀️.rs' not in carrier_root.read_text()
leaf_deps = tomllib.loads(carrier_root.with_name("Cargo.toml").read_text())["dependencies"]
main_deps = tomllib.loads(package_root.with_name("Cargo.toml").read_text())["dependencies"]
assert "semio-s-artifact-stdio-pdf-snapshot-2" not in leaf_deps
assert "semio-s-artifact-stdio-pdf-snapshot-carrier" in main_deps
for filename, traits in case["providers"].items():
    content = (root / filename).read_text()
    for trait in traits:
        assert re.search(fr"\bimpl [^\n]*\b{trait}\s+for {case['record']}\b", content), (filename, trait)
print("Local record, nine required implementation declarations, and independent signature ownership agree")
