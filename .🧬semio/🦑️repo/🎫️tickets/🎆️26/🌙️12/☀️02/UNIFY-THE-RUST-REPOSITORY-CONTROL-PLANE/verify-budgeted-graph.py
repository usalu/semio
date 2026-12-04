"""🔏️ Run the issued eight-partition storage proof from a physical source checkout."""
from pathlib import Path
import os
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
bun, stage, volume = sys.argv[1:]
worker = generated / "entry/debug/examples/graph-store-custody-interop"
with (generated / "budgeted-graph-interop.log").open("wb") as output:
    result = subprocess.run([bun, "-e", (ticket / "verify-budgeted-graph.ts").read_text()], cwd=stage,
        env=dict(os.environ, SEMIO_FIXTURE_VOLUME=volume, SEMIO_NATIVE_STORAGE_BACKEND="directory-partition",
                 SEMIO_NAMESPACE_BINARY=str(worker)), timeout=120, stdout=output, stderr=subprocess.STDOUT)
sys.exit(result.returncode)
