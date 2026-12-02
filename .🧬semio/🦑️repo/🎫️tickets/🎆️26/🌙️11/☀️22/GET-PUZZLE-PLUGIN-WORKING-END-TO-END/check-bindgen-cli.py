"""🧮 Compare the rebuilt browser CLI with the repository's pinned generator."""

import os
from pathlib import Path
import subprocess
import sys

generated = Path(__file__).resolve().parent / "🗑️generated"
probe = generated / "bindgen-memory"
executable = "wasm-bindgen.exe" if os.name == "nt" else "wasm-bindgen"
original = Path(".cache/b/r/m/cargo/home/bin") / executable
candidate = probe / "target/release" / executable
fixture = probe / "fixture.wasm"
assert fixture.is_file()
assert subprocess.check_output([original, "--version"]) == subprocess.check_output([candidate, "--version"])
options = ["--typescript", "--target", "web", "--out-name", "semio_puzzle"]

def bind(tool, source, output, *flags):
    subprocess.run([tool, source, "--out-dir", output, *options, *flags], check=True)

stock = probe / "stock-cli"
patched = probe / "patched-cli"
bind(original, fixture, stock, "--remove-producers-section")
bind(candidate, fixture, patched, "--remove-producers-section")
names = {path.relative_to(stock) for path in stock.rglob("*") if path.is_file()}
assert names == {path.relative_to(patched) for path in patched.rglob("*") if path.is_file()}
for name in names:
    assert (stock / name).read_bytes() == (patched / name).read_bytes(), name
print(f"Pinned version and {len(names)} generated files agree byte for byte after disabling producer metadata", flush=True)

if len(sys.argv) > 1:
    os.environ.setdefault("RAYON_NUM_THREADS", "1")
    flags = ["--no-demangle", "--remove-name-section", "--remove-producers-section"] if "--compact" in sys.argv[2:] else []
    bind(candidate, Path(sys.argv[1]), probe / "cli-pkg", *flags)
