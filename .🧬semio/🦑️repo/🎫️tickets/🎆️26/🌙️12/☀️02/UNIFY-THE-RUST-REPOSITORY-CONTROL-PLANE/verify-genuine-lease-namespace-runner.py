import json
import os
from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
mount = json.loads((ticket / "🗑️generated" / "lease-namespace-mount.json").read_text())["mount"]
stage = os.environ.get("SEMIO_ORIGINAL_STAGE", "/Volumes/semio-input-proof/n/rp-2q83bvls")
bun = os.environ.get("SEMIO_BUN", "/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
source = (ticket / "verify-genuine-lease-namespace.ts").read_text()
env = dict(os.environ, SEMIO_FIXTURE_MOUNT=mount, SEMIO_NATIVE_STORAGE_BACKEND="directory-partition")
subprocess.run([bun, "-e", source], cwd=stage, env=env, check=True, timeout=90)
