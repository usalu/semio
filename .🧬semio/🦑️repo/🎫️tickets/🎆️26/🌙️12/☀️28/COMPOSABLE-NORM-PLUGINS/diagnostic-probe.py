from pathlib import Path
import json, os, subprocess
root = Path(__file__).resolve().parent
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
out = root / "🗑️generated"
out.mkdir(exist_ok=True)
args = [rustc, str(root / "diagnostic-probe.rs"), "--target", "wasm32-wasip2", "--error-format=json", "-C", "linker=" + str(root / "diagnostic-linker.sh"), "-o", str(out / "probe.wasm")]
args += ["-Clink-arg=" + str(i) + "x" * 100 for i in range(800)]
r = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
lines = r.stderr.splitlines()
print("exit", r.returncode, "bytes", len(r.stderr), "lines", len(lines), "marker", b"LINKER_UNIQUE_ERROR_28417" in r.stderr)
for i, line in enumerate(lines):
 try:
  value = json.loads(line)
  print("record", i, "valid", len(line), value.get("message"))
 except ValueError as error:
  print("record", i, "invalid", len(line), error, repr(line[-120:]))
