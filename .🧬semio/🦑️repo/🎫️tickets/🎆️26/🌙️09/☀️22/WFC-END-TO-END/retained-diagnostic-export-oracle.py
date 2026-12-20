import re
from pathlib import Path

base = Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained")
inner = (base / "🦀️.rs").read_text()
outer = (base / "📦️packages/🦀️rust/🦀️.rs").read_text()
exports = re.findall(r"pub use retained::\{([^}]*)\}", outer, re.S)
assert exports, "retained root export is absent"
for name in ("RetainedDiagnosticList", "RetainedDiagnosticPart", "TextReadView"):
    assert re.search(r"\b" + name + r"\b", inner), name
    assert any(re.search(r"\b" + name + r"\b", row) for row in exports), name
print("validated three retained diagnostic types and root exports")
