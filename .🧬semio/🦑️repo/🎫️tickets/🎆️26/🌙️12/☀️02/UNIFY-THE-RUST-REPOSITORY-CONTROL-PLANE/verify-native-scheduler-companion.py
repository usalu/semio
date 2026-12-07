"""🧿️ Verify native reservations and mixed-writer scheduler custody with the coherent CLI library."""
from hashlib import file_digest
from pathlib import Path
import runpy
import subprocess
import sys

ticket = Path(__file__).resolve().parent
proof = runpy.run_path(str(ticket / "verify-graph-paid-label.py"))
scheduler = Path(sys.argv[1]).resolve()
generated = ticket / "🗑️generated"
lane = generated / "trnative"
out = generated / "sched-merge"
out.mkdir(exist_ok=True)
scratch = out / "native"
scratch.mkdir(exist_ok=True)
for crate, expected in zip(("semio_framework_repo_cli", "semio_framework_repo_scheduler_ticket"), sys.argv[2:], strict=True):
    artifact = lane / f"lib{crate}.rlib"
    with artifact.open("rb") as stream:
        assert file_digest(stream, "sha256").hexdigest() == expected, artifact
    proof["built"][crate] = artifact
owner = scheduler / "🧪️tests/🧿️companion"
actor = out / "companion"
proof["compile_package"](owner, actor, test=True)
env = {**proof["env"], "SEMIO_TEST_ARTIFACT_DIR": str(scratch), "TMPDIR": str(scratch)}
subprocess.run([actor, "--test-threads=1"], env=env, check=True)
subprocess.run([proof["gate"], "tools", "exec", "--light", "bun", "--",
    ticket / "verify-scheduler-merge-journal.mjs", scheduler, actor], env=env, check=True)
