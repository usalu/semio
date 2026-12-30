from pathlib import Path
import os, shutil, subprocess, sys
try:
    import resource
except ImportError:
    resource = None
here = Path(__file__).resolve().parent
root = here.parents[6]
out = here / "🗑️generated"
source = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📥️import/⏱️progress/🦀️.rs"
rustc = os.environ.get("RUSTC") or shutil.which("rustc")
if not rustc:
    paths = sorted((Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc*"))
    rustc = str(paths[0]) if paths else None
if not rustc: raise SystemExit("pinned Rust compiler unavailable")
binary = out / ("pdf-idle-test.exe" if os.name == "nt" else "pdf-idle-test")
result = subprocess.run([rustc, "--edition=2021", "--test", "--crate-name", "pdf_idle_progress", str(source), "-o", str(binary)], capture_output=True, text=True)
(out / "pdf-idle-compile.log").write_text(result.stdout + result.stderr)
if result.returncode:
    print("idle compile failed; diagnostics in ticket log")
else:
    run = subprocess.run([str(binary)], capture_output=True, text=True)
    (out / "pdf-idle-test.log").write_text(run.stdout + run.stderr)
    print(run.stdout, end="")
    result = run
print("idle exit=", result.returncode, "maxrss=", resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss if resource else "unavailable")
sys.exit(result.returncode)
