import json
import os
import subprocess
import sys
from pathlib import Path


compiler, build_dir, receipt, source, output_dir = map(Path, sys.argv[1:])
metadata = json.loads(receipt.read_text(encoding="utf-8"))
output_dir.mkdir(parents=True, exist_ok=True)
by_fingerprint = {}
for entry in build_dir.glob("*/*/fingerprint/lib-*"):
    if entry.suffix == "":
        by_fingerprint[(entry.name.removeprefix("lib-"), entry.read_text().strip())] = entry.parent.parent

externs = []
for _, name, _, fingerprint in metadata["deps"]:
    signature = fingerprint.to_bytes(8, "little").hex()
    unit = by_fingerprint[(name, signature)]
    candidates = [unit / "out" / f"lib{name}-{unit.name}{suffix}" for suffix in (".rmeta", ".rlib", ".dylib", ".so")]
    artifacts = [candidate for candidate in candidates if candidate.is_file()]
    if not artifacts:
        raise FileNotFoundError(f"Compiled dependency {name} in {unit}")
    for artifact in artifacts:
        externs.extend(["--extern", f"{name}={artifact}"])

search = []
for path in build_dir.glob("*/*/out"):
    search.extend(["-L", f"dependency={path}"])
    if any(path.glob("*.a")):
        search.extend(["-L", f"native={path}"])

name = receipt.stem.removeprefix("test-integration-test-")
output = output_dir / (name + (".exe" if os.name == "nt" else ""))
compiled = subprocess.run([compiler, "--test", "--edition=2024", "--crate-name", name, *externs, *search, source, "-o", output])
if compiled.returncode:
    raise SystemExit(compiled.returncode)
raise SystemExit(subprocess.run([output]).returncode)
