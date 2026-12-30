"""🧲 Compile the exact staged snap owner filter against the shared neutral vectors."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
fragment = json.loads((ticket / "bim-snap-visible-fragment-0757.json").read_text(encoding="utf-8"))
digest = fragment[0]["after"]
source = (generated / "sheet-objects" / digest).read_bytes()
assert hashlib.sha256(source).hexdigest() == digest
snap = source.decode("utf-8")
start = snap.index("    fn excluded(")
end = snap.index("\n    fn best", start)
filter_code = snap[start:end]
assert snap.count("self.excluded(") == 4
vectors = json.loads((ticket / "bim-snap-visible-vectors.json").read_text(encoding="utf-8"))
ids = sorted({owner for row in vectors for owner in row["owners"] if owner is not None})
literal = lambda value: json.dumps(value, ensure_ascii=False)
names = ", ".join(literal(value) for value in ids)
rows = []
for number, row in enumerate(vectors):
    owners = ", ".join("u32::MAX" if owner is None else str(ids.index(owner)) for owner in row["owners"])
    hidden = ", ".join(literal(value) for value in row["hidden"])
    excluded = str(not row["admitted"]).lower()
    rows.append(f'let hidden: &[&str] = &[{hidden}]; assert_eq!(index.excluded(&[{owners}], &[], &|id| !hidden.contains(&id)), {excluded}, "vector {number}");')
rows.append('assert!(index.excluded(&[0], &[NAMES[0].into()], &|_| true));')
rows.append('assert!(!index.excluded(&[u32::MAX], &[NAMES[0].into()], &|_| false));')
program = (
    "struct SnapIndex { elements: u32, names: Vec<Box<str>> }\n"
    "impl SnapIndex {\n" + filter_code + "}\n"
    + f"const NAMES: &[&str] = &[{names}];\n"
    + "fn main() { let index = SnapIndex { elements: NAMES.len() as u32, names: NAMES.iter().copied().map(Box::from).collect() };\n"
    + "\n".join(rows) + "\n}"
)
with tempfile.TemporaryDirectory(dir=generated, prefix="snap-ownership-") as directory:
    directory = Path(directory)
    source = directory / "check.rs"
    binary = directory / ("check.exe" if os.name == "nt" else "check")
    source.write_text(program, encoding="utf-8")
    subprocess.run(["rustc", "--edition=2024", str(source), "-o", str(binary)], check=True, timeout=20)
    subprocess.run([str(binary)], check=True, timeout=5)
print(f"Exact Rust filter passed {len(vectors)} shared owner vectors plus explicit-visibility and grid exclusion checks.")
