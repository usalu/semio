"""💽 Retry the private native diagnostic once the local build volume meets its recorded floor."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import time

ticket = Path(__file__).parent.resolve()
logs = ticket / "🗑️generated"
source = Path.home() / ".rb/rc-bdc1"
output = Path.home() / ".rb/t/native/t/wasm32-wasip2/release/semio_hub_remodel_component.wasm"
minimum = 13 * 2**30 + 2**29
previous = output.stat()
last_notice = -300.0
while (free := shutil.disk_usage("/").free) < minimum:
    now = time.monotonic()
    if now - last_notice >= 300:
        print(f"Native diagnostic waiting for the repository disk floor: {free / 2**30:.2f} GiB available", flush=True)
        last_notice = now
    time.sleep(30)
print(f"Local free space meets the native build floor: {free / 2**30:.2f} GiB", flush=True)
environment = {**os.environ, "SEMIO_JOBS": "1", "SEMIO_MACHINE_STATE_DIRECTORY": "/Volumes/SemioBuild/state"}
repo = shutil.which("repo")
if not repo:
    raise SystemExit("repo binary unavailable")
command = [repo, "capacity", "run", "--memory=2048", "--cpu=1", "--",
           "/usr/bin/lockf", "-k", str(logs / "component-turn.lock"),
           "sh", str(ticket / "🐍️native-component.sh"), str(source)]
subprocess.run(command, env=environment, check=True)
built = output.stat()
if (built.st_ino, built.st_mtime_ns) == (previous.st_ino, previous.st_mtime_ns):
    raise SystemExit("Cargo did not issue a new linked component")
with output.open("rb") as component:
    digest = hashlib.sha256()
    for block in iter(lambda: component.read(1024 * 1024), b""):
        digest.update(block)
    print(f"Native component {built.st_size} bytes, SHA-256 {digest.hexdigest()}", flush=True)
