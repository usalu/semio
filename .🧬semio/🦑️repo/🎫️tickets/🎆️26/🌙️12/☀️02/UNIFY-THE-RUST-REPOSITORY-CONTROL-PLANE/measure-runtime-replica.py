"""⏱️ Times public version startup with a readable user runtime during the primary mount outage."""
import hashlib
import os
import json
from pathlib import Path
import statistics
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
root = next(path for path in ticket.parents if (path/"Cargo.toml").is_file())
if os.environ.get("SEMIO_RUNTIME_CACHE"):
    cache = Path(os.environ["SEMIO_RUNTIME_CACHE"])
else:
    base = Path(os.environ["LOCALAPPDATA"]) if os.name == "nt" else (
        Path.home() / "Library/Caches" if sys.platform == "darwin" else Path(os.environ.get("XDG_CACHE_HOME", Path.home()/".cache")))
    cache = base / "semio/runtimes"
expected_store = os.fsencode(str(cache / "bun") + os.sep)
rows = []
for binary in map(Path, sys.argv[1:]):
    rows.append({"binary":str(binary),"sha256":hashlib.sha256(binary.read_bytes()).hexdigest(),"microseconds":[]})
for iteration in range(13):
    for row in rows[::(-1 if iteration % 2 else 1)]:
        start = time.monotonic_ns()
        process = subprocess.run([row["binary"],"--lang=en","--version"],cwd=root,capture_output=True,timeout=8)
        elapsed = (time.monotonic_ns()-start)//1000
        if process.returncode or expected_store not in process.stdout:
            raise RuntimeError((process.returncode,process.stdout,process.stderr))
        row["microseconds"].append(elapsed)
for row in rows:
    print(row["sha256"][:12],row["microseconds"][0],statistics.median(row["microseconds"][1:]),max(row["microseconds"][1:]))
out = ticket/"🗑️generated"/("runtime-replica-timing-"+rows[-1]["sha256"][:10]+".json")
out.write_text(json.dumps(rows,indent=2))
