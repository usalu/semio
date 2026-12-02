"""🦀 Check the parser and the sealed descriptor source without launching another managed build."""

import hashlib
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
repo = Path.cwd()
base = next(repo.glob("✏️s/**/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"))
schema = base / "🧬️schema"
inferences = schema / "💡️inferences"
address = inferences / "🧭️cell-address"
mutations = schema / "🧬️mutations"
canonical = mutations / "🧭️canonical-edit"
checked = [
    address / "🦀️.rs",
    address / "🔤️shared-string-index" / "🦀️.rs",
    address / "🔤️shared-string-table" / "🦀️.rs",
    address / "🧭️worksheet-identity" / "🦀️.rs",
    inferences / "🌿️xml-edits" / "🦀️.rs",
    canonical / "🦀️.rs",
    canonical / "🔁️restore-shared" / "🦀️.rs",
    mutations / "🔁️restore-shared-formula" / "🦀️.rs",
    mutations / "🧪️tests" / "🔬️formula-laws" / "🦀️.rs",
]
for file in checked:
    subprocess.run(
        ["rustc", "--edition=2024", "-Zunpretty=ast-tree", str(file)],
        stdout=subprocess.DEVNULL,
        env={**os.environ, "RUSTC_BOOTSTRAP": "1"},
        check=True,
    )
print(f"Rust parsed {len(checked)} live restore, address and formula law files")
log = ticket / "🗑️generated" / "xlsx-native-editor-descriptors-current-dec02.log"
sealed = Path(sys.argv[1])
unit = (base / "✏️editor" / "📋️clipboard" / "🧪️tests" / "🔬️unit" / "🦀️.rs").relative_to(repo)
body = log.read_text()
assert "Source snapshot sha256:2032352ca349" in body and str(sealed) in body
candidate = sealed / unit
source = candidate.read_text()
calls = [line for line in source.splitlines() if "native_edit_extent(&classified" in line]
assert len(calls) == 1
assert "InteractionState::default()).is_some()" in calls[0] and "None" not in calls[0]
print("Managed descriptor lane has the corrected test call", hashlib.sha256(candidate.read_bytes()).hexdigest())
