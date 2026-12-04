"""🏠 Verify an unbound workspace has the same actionable failure on every public entry."""
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
checkout = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
fixture = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🧪️tests/missing-checkout.json"
case = json.loads(fixture.read_bytes())
outside = Path(checkout.anchor)
assert not (outside / "📋️project.json").exists()
env = {k:v for k,v in os.environ.items() if not k.startswith("SEMIO_") and k != "REPO_ROOT"}
env.update(SEMIO_WORKSPACE_ROOT=str(outside), XDG_DATA_HOME=str(ticket / "🗑️generated/no-stage0"))
outcomes = []
for command in case["commands"]:
    p = subprocess.run([sys.argv[1], *command], cwd=outside, env=env, capture_output=True, text=True, timeout=5)
    assert p.returncode and not p.stdout and all(word in p.stderr for word in case["required"]), (command, p)
    outcomes.append((p.returncode, p.stderr))
assert len(set(outcomes)) == 1
print(len(outcomes), "public commands share the workspace diagnostic")
