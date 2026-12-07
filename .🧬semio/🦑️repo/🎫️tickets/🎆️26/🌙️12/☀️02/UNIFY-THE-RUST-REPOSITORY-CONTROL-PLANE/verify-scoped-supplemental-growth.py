"""🌱️ Compare the real resident rebuild owner on an isolated retained and marked ledger."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
workspace = Path.cwd()
actor = generated / "capacity-lock-actor"
assert hashlib.sha256(actor.read_bytes()).hexdigest() == "4b16b88508e3d4bbed9461ea767915b9b6c2b8d0fb6b7480fd2d104798d7ccb9"
repo = Path(os.environ["SEMIO_SCOPED_GROWTH_REPO"])
base = {key: value for key, value in os.environ.items()
        if not key.startswith(("SEMIO_HOST_CAPACITY_", "SEMIO_AGENT_SESSION")) and
        key not in {"SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID", "SEMIO_SCHEDULED_JOB", "SEMIO_TOOL_REPO", "SEMIO_REPO_BINARY"}}
vectors = json.loads((ticket / "verify-scoped-supplemental-growth.json").read_bytes())
receipt = []
with tempfile.TemporaryDirectory(prefix="scoped-grow-", dir=generated) as scratch:
    for vector in vectors:
        case = vector["case"]
        store = Path(scratch) / case
        if vector["marked"]:
            subprocess.run([actor, "--init", store], check=True, capture_output=True)
        env = dict(base, NODE_ENV="test", SEMIO_HOST_CAPACITY_DIRECTORY=str(store),
                   SEMIO_TOOL_REPO=str(repo), SEMIO_SCHEDULER_DIRECTORY=str(store / "scheduler"),
                   SEMIO_AGENT_SESSION_DIRECTORY=str(store / "sessions"))
        command = [str(repo), "--repo", str(workspace), "--lang=en", "tools", "exec", "--light",
                   "bun", "--", str(ticket / "verify-scoped-supplemental-growth.ts"), case]
        actual = subprocess.run(command, cwd=workspace, env=env, capture_output=True, text=True, timeout=30)
        row = json.loads(actual.stdout)
        assert not list((store / "grants").glob("*.json")), row
        assert not list((store / "queue").glob("*.json")), row
        receipt.append(dict(row, exit=actual.returncode, stderr=actual.stderr[-2000:]))

(generated / "routes" / "scoped-supplemental-growth.json").write_text(json.dumps(receipt, indent=2) + "\n")
print(json.dumps(receipt))
raise SystemExit(any(row["exit"] != 0 for row in receipt))
