"""🔬 Check whether Cargo reuses one target directory between the live tree and a content-addressed snapshot."""

from pathlib import Path
import os
import subprocess
import sys
import time

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
sys.path.insert(0, str(ticket))
from puzzle_source_snapshot import materialize

root = Path.cwd()
generated = ticket / "🗑️generated/snapshot-probe"
package = sys.argv[1]
owner = "🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust"
started = time.time()
tree, digests = materialize(root, generated)
print(f"snapshot {len(digests)} files in {time.time() - started:.1f}s", flush=True)
toolchain, = (root / ".cache/b/t/m/r").glob("*/toolchains/nightly-*/bin")
environment = {
    **os.environ, "RUSTC": str(toolchain / "rustc"), "RUSTC_WRAPPER": "",
    "PATH": os.pathsep.join((str(toolchain), os.environ["PATH"])),
    "CARGO_HOME": str(root / ".cache/b/r/m/cargo/home"), "CARGO_INCREMENTAL": "0",
    "CARGO_TARGET_DIR": str(generated / "t"), "CARGO_BUILD_BUILD_DIR": str(generated / "b"),
}
order = sys.argv[2:] or ["live", "snapshot", "live-again", "snapshot-again"]
for label, base in ((name, root if name.startswith("live") else tree) for name in order):
    started = time.time()
    run = subprocess.run([toolchain / "cargo", "check", "--offline", "--locked", "-p", package, "--jobs", "1"],
                         cwd=base / owner, env=environment, capture_output=True, text=True)
    lines = run.stderr.splitlines()
    (generated / f"{label}.stderr").write_text(run.stderr)
    compiled = sum(1 for line in lines if line.strip().startswith(("Compiling", "Checking")))
    print(f"{label}: rc={run.returncode} compiled={compiled} {time.time() - started:.1f}s {lines[-1] if lines else ''}", flush=True)
    print("  recompiled:", " ".join(line.split()[1] for line in lines if line.strip().startswith(("Compiling", "Checking")))[:900], flush=True)
    if run.returncode:
        print("\n".join(lines[-15:]))
        break
