"""🔬 Probe only the pre-ledger growth-contract refusal in disposable custody."""
import hashlib
import json
import os
import subprocess
import tempfile
from pathlib import Path

workspace = Path(__file__).resolve().parents[7]
candidate = workspace / ".🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo"
receipt = json.loads((candidate / "release-source.json").read_text())
binary = (candidate / "repo").resolve(strict=True)
expected = "551341c6cd9d21db89e7bf6ea58b9c6df0f59a49432beecec3230086c751846d"
assert receipt["source"].startswith("b74d9a362071") and receipt["binary"]["sha256"] == expected
assert hashlib.sha256(binary.read_bytes()).hexdigest() == expected
assert binary.parent.parts[-2:] != (".local", "bin")
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="growth-probe-", dir=generated) as name:
    root = Path(name).resolve()
    (root / "package.json").write_text(json.dumps({"workspaces": []}))
    (root / "📋️project.json").write_text("{}")
    schema = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json"
    policy = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"
    schema.parent.mkdir(parents=True)
    policy.parent.mkdir(parents=True)
    schema.write_text("{}")
    policy.write_text("{\"hostCapacity\":{}}")
    ledger = root / "ledger"
    env = {"PATH": os.defpath, "LANG": "en_US.UTF-8", "SEMIO_WORKSPACE_ROOT": str(root), "SEMIO_HOST_CAPACITY_DIRECTORY": str(ledger)}
    result = subprocess.run([str(binary), "--hold-capacity-growth-v1"], cwd=root, env=env, input=b"", capture_output=True, timeout=10, check=False)
    assert result.returncode == 78, (result.returncode, result.stdout, result.stderr)
    assert b"capacity contract changed" in result.stderr and not result.stdout
    assert not ledger.exists()
    assert hashlib.sha256(binary.read_bytes()).hexdigest() == expected
    print(json.dumps({"candidateSha256": expected, "source": receipt["source"], "exit": result.returncode, "stderr": result.stderr.decode().strip(), "ledgerCreated": False}))
