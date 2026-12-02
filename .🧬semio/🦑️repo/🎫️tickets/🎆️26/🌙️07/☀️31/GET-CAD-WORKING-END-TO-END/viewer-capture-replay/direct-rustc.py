from pathlib import Path
import os, shlex, subprocess, sys
here = Path(__file__).resolve().parent
ticket = here.parent
root = ticket.parents[6]
generated = ticket / "🗑️generated"
compiler = next(arg for arg in shlex.split((generated / "viewer-hub-rustc-command.txt").read_text()) if Path(arg).name == "rustc" and Path(arg).is_file())
logged = next(line for line in (generated / "link-cad-viewer-archive.log").read_text().splitlines() if line.startswith("  process didn't exit successfully: `"))
args = shlex.split(logged.partition("`")[2].rpartition("` (")[0])[1:]
source = str(here / "direct.rs")
checking = sys.argv[1:] == ["--check"]
output = str(ticket / "🗑️generated" / ("captured-viewer-replay.rmeta" if checking else "captured-viewer-replay"))
result = [compiler]
i = 0
while i < len(args):
    value = args[i]
    if value == "--crate-name": result.extend([value, "captured_viewer_replay"]); i += 2; continue
    if value == "--out-dir": i += 2; continue
    if value == "-C" and args[i + 1].startswith("extra-filename="): i += 2; continue
    if value == "-C" and args[i + 1].startswith("metadata="): result.extend(["-C", "metadata=captured_viewer_replay_20261201"]); i += 2; continue
    if value.endswith(".rs") and not value.startswith("--"): result.append(source); i += 1; continue
    if value.startswith("--emit="): result.append("--emit=metadata" if checking else "--emit=link"); i += 1; continue
    if value.startswith("--error-format=") or value.startswith("--json="): i += 1; continue
    result.append(value); i += 1
result.extend(["-Zthreads=1", "-Clink-arg=--ld-path=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/ld64.lld", "-Clink-arg=-Wl,--threads=1", "-o", output])
externs = [result[i + 1].split("=", 1)[-1] for i, x in enumerate(result[:-1]) if x == "--extern" and "=" in result[i + 1]]
missing = [x for x in externs if not Path(x).is_file()]
if missing: raise SystemExit("missing captured externs: " + ", ".join(missing))
if not root.joinpath("🌎️hub").is_dir(): raise SystemExit("repository root is not resolved")
print(f"captured rustc args: {len(result)}; extern files: {len(externs)}; dependency search paths: {result.count(chr(45) + chr(76))}", flush=True)
if not checking and sys.argv[1:] != ["--run"]: raise SystemExit("dry run only; pass --check or --run inside an admitted capacity grant")
build_env = os.environ.copy()
build_env["SDKROOT"] = "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"
build_env["CAD_HUB_SURFACE_TESTS"] = str(root / "🌎️hub" / "🧩️compositions" / "📐️cad" / "🧪️tests" / "🔬️surface" / "🦀️.rs")
status = subprocess.run(result, cwd=root / "🌎️hub", env=build_env).returncode
if status: raise SystemExit(f"bounded viewer rustc exited with code {status}")
if checking: raise SystemExit(0)
env = os.environ.copy()
env["CAD_CAPTURE_ARCHIVE"] = str(ticket / "🗑️generated" / "journey" / "cad-edited-demo-archive-en.json")
env.setdefault("RUST_MIN_STACK", "67108864")
tests = ("capture::captured_edited_demo_restores_into_viewer", "surface::cad_viewer_restores_the_edited_editor_archive")
listed = subprocess.run([output, "--list"], cwd=root, env=env, capture_output=True, text=True, check=True).stdout.splitlines()
if any(f"{test}: test" not in listed for test in tests): raise SystemExit("expected viewer tests are missing from the replay binary")
verdicts = [subprocess.run([output, "--nocapture", "--exact", test], cwd=root, env=env).returncode for test in tests]
raise SystemExit(int(any(verdicts)))
