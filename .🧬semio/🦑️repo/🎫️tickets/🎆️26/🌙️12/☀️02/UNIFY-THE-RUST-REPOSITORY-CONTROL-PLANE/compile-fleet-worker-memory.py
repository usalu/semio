from pathlib import Path
import subprocess
import sys

compiler, = sys.argv[1:]
ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
deps = generated / "entry/debug/deps"
arguments = [compiler, "--edition=2021", "-C", "debuginfo=0", "-L", f"dependency={deps}"]
for crate in ("serde_json", "semio_framework_filesystem_workspace", "semio_framework_repo_dashboard_fleet", "semio_framework_schema_validator"):
    rlib = max(deps.glob(f"lib{crate}-*.rlib"), key=lambda file: file.stat().st_mtime)
    arguments.extend(["--extern", f"{crate}={rlib}"])
subprocess.run([*arguments, str(ticket / "verify-fleet-worker-memory.rs"), "-o", str(generated / "fleet-worker-memory")], check=True)
