import os
from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
root = Path(os.environ.get("SEMIO_WORKSPACE_ROOT", "/Users/ueli/Documents/semio"))
bun = os.environ.get("SEMIO_BUN", "/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
source = (ticket / "verify-retained-lease-namespace.ts").read_text().replace("const ticket = import.meta.dir;", "const ticket = process.env.SEMIO_TICKET_ROOT!;")
env = dict(os.environ, SEMIO_WORKSPACE_ROOT=str(root), SEMIO_TICKET_ROOT=str(ticket))
subprocess.run([bun, "-e", source], cwd="/private/tmp", env=env, check=True, timeout=15)
