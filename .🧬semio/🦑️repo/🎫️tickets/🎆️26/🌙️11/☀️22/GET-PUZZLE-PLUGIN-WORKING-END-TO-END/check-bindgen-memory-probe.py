"""🔬 Compare binding output on a small Wasm module and run the verified probe on Puzzle."""

import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
probe = generated / "bindgen-memory"
executable_suffix = ".exe" if os.name == "nt" else ""
experiment = probe / "target/release" / f"puzzle-bindgen-memory-probe{executable_suffix}"
pinned = Path(".cache/b/r/m/cargo/home/bin") / f"wasm-bindgen{executable_suffix}"

fixture = probe / "fixture.wasm"
fixture.write_bytes(bytes.fromhex(
    "0061736d01000000"  # Wasm magic and version
    "01070160027f7f017f"  # (i32, i32) -> i32
    "03020100"  # one local function
    "070701036164640000"  # export add
    "0a09010700200020016a0b"  # return the two arguments' sum
))
baseline = probe / "baseline"
reduced = probe / "reduced"
subprocess.run([
    pinned, fixture, "--out-dir", baseline, "--out-name", "semio_puzzle",
    "--target", "web", "--typescript", "--no-demangle",
    "--remove-name-section", "--remove-producers-section",
], check=True)
subprocess.run([experiment, fixture, reduced], check=True)
files = sorted(file.relative_to(baseline) for file in baseline.rglob("*") if file.is_file())
assert files == sorted(file.relative_to(reduced) for file in reduced.rglob("*") if file.is_file())
for name in files:
    assert (baseline / name).read_bytes() == (reduced / name).read_bytes(), name
print(f"Pinned and reduced-memory bindgen emitted {len(files)} byte-identical files", flush=True)

if len(sys.argv) > 1:
    os.environ.setdefault("RAYON_NUM_THREADS", "1")
    subprocess.run([experiment, sys.argv[1], probe / "pkg"], check=True)
