"""🧪 Run a focused CAD law from a newly linked repository test executable."""
from pathlib import Path
import os
import subprocess
import sys
import time
import tomllib

source, label, test_filter, *extra = sys.argv[1:]
ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
generated = ticket / "🗑️generated"
editor = root / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
build_log = generated / f"link-{source}.log"
exit_log = generated / f"link-{source}.txt"
latest_required = max(Path(name).stat().st_mtime for name in extra)
deadline = time.monotonic() + 3600
while time.monotonic() < deadline:
    if build_log.exists():
        lines = build_log.read_text(errors="replace").splitlines()
        running = next((line for line in reversed(lines) if line.lstrip().startswith("Running ")), None)
        if running:
            executable = Path(running.rsplit(" (", 1)[1][:-1])
            if executable.is_file() and executable.stat().st_mtime >= latest_required:
                break
    if exit_log.exists() and exit_log.stat().st_mtime >= latest_required and "cargo exit " in exit_log.read_text():
        raise SystemExit(f"{source} did not link a current executable")
    time.sleep(5)
else:
    raise SystemExit(f"{source} did not link before the deadline")

stack = tomllib.loads((root / ".cargo/config.toml").read_text())["env"]["RUST_MIN_STACK"]
temporary = generated / f"{label}-tmp"
temporary.mkdir(exist_ok=True)
with (generated / f"{label}.log").open("w") as out:
    print(f"Native executable {executable} with Cargo stack {stack}", file=out, flush=True)
    env = {**os.environ, "RUST_MIN_STACK": stack, "TMPDIR": str(temporary)}
    result = subprocess.run([executable, test_filter, "--test-threads=1", "--nocapture"], cwd=editor, env=env, stdout=out, stderr=subprocess.STDOUT, timeout=int(os.environ.get("CAD_NATIVE_FOLLOWUP_TIMEOUT_S", "900"))).returncode
    print(f"native executable exit {result}", file=out)
    out.flush()
    if result == 0 and "0 passed;" in (generated / f"{label}.log").read_text():
        raise SystemExit(f"{label} ran zero matching tests")
raise SystemExit(result)
