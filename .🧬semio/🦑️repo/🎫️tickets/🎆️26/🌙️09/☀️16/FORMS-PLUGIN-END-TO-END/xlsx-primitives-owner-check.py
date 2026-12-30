"""🧾 Check worksheet primitive ownership and unchanged implementation bytes."""
from hashlib import sha256
from pathlib import Path
import tomllib

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences")
expected = {
    "📐️cell-placement/🦀️.rs": "bda3aaf0619b1ac2c3f6e70529f8c3a4f5992231b1ddb5ee95341d9b15831371",
    "📚️inventory/🦀️.rs": "34bf170b0101473b00b53ea95681e01e3d0a6195777a9f3d78b834197619914b",
    "📚️inventory/📐️rectangle-scan/🦀️.rs": "386df425adc98c6f50846cfa3280798737568db9c035f2f253d4f7dcfb10026d",
    "🧮️cell-nodes/🦀️.rs": "1cc9ed1764c086502dc973c408d7d238dba9c71bcbda715d18546f3b91e902d0",
    "🌿️xml-edits/🦀️.rs": "8b8ef83e3ff461ca73ca1229a608ee2cb4eb230ad2fd7ceb5bd4af22a26936eb",
    "🧾outline/🦀️.rs": "78321be363d1cc9d71a66deff800d441badeca450951af97a3dbbe9aaa596669",
}
for path, digest in expected.items():
    assert sha256((base / path).read_bytes()).hexdigest() == digest, path
leaf = base / "🧩️worksheet-primitives/📦️packages/🦀️rust"
manifest = tomllib.loads((leaf / "Cargo.toml").read_text())
assert manifest["package"]["name"] == "semio-s-artifact-stdio-xlsx-base-worksheet-primitives"
assert "semio-s-artifact-stdio-xlsx-base-inferences" not in manifest["dependencies"]
owner = tomllib.loads((base / "📦️packages/🦀️rust/Cargo.toml").read_text())
assert (base / "📦️packages/🦀️rust" / owner["dependencies"]["semio-s-artifact-stdio-xlsx-base-worksheet-primitives"]["path"]).resolve() == leaf.resolve()
root = (base / "📦️packages/🦀️rust/🦀️.rs").read_text()
for name in ("cell_placement", "inventory", "cell_nodes", "xml_edits", "outline"):
    assert name in root and name in (leaf / "🦀️.rs").read_text()
print("unchanged primitives are exposed through the acyclic leaf")
