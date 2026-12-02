"""🎟️ Link the current actor return slot against the retained native testkit graph."""
from pathlib import Path
import os
import subprocess
import sys

ticket = Path(__file__).resolve().parent
reference = ticket / "check-current-puzzle2d-lookup-native.py"
ctx = {"__file__": str(reference)}
exec(compile(reference.read_text().split('print("Compiling current snapshot library', 1)[0], str(reference), "exec"), ctx)
ctx["output"] = ticket / "🗑️generated/actor-partial-lend"
ctx["output"].mkdir(exist_ok=True)
exe = ctx["output"] / ("actor-lend.exe" if os.name == "nt" else "actor-lend")
external = {name: ctx["direct"][name] for name in ("semio_framework_job", "semio_framework_value")}
flags = ["--test", "-C", "link-arg=-Wl,--strip-debug"] if sys.platform == "linux" else ["--test"]
ctx["compile_rust"](ticket / "actor-partial-lend.rs", exe, "actor_partial_lend", Path.cwd(), external, flags)
raise SystemExit(subprocess.run([exe, "partial_lend", "--nocapture", "--test-threads=1"]).returncode)
