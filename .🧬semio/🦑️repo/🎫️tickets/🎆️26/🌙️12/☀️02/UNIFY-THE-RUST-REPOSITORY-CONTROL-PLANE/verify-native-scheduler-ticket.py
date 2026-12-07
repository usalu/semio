"""🎟️ Compile and test the current scheduler ticket against authenticated cached dependencies."""
from pathlib import Path
import runpy
import subprocess
import sys

ticket = Path(__file__).resolve().parent
proof = runpy.run_path(str(ticket / "verify-graph-paid-label.py"))
owner = Path(sys.argv[1]).resolve() / "🎟️ticket"
output = ticket / "🗑️generated" / "sched-merge" / "ticket-laws"
output.parent.mkdir(exist_ok=True)
proof["compile_package"](owner, output, test=True)
subprocess.run([output, "--test-threads=1"], env=proof["env"], check=True)
