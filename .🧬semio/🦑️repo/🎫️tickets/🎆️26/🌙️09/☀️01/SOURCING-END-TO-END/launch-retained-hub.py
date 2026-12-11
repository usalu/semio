"""Start an authenticated Hub on a retained cut and record owner custody."""
import os
from pathlib import Path
import re
import socket
import subprocess
import sys

ticket = Path(__file__).parent.resolve()
os.umask(0o077)
with socket.socket() as port:
    port.bind(("127.0.0.1", 8789))
attempt, *cuts = sys.argv[1:]
if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,47}", attempt) or len(cuts) > 1 or any(not re.fullmatch(r"[0-9a-f]{64}", cut) for cut in cuts):
    raise ValueError("An attempt name and optional exact source digest are required")
out = ticket / "🗑️generated" / attempt
out.mkdir()
env = dict(os.environ, SEMIO_BUILD_MODE="release")
source = f"--source-cut={cuts[0]}" if cuts else "--source-cut"
command = ["repo", "./📜️script.ts", "dev", "hub", "http://127.0.0.1:8789", "--packages", "stdio,stdio-text,gis,sourcing,space", source]
if cuts:
    (out / "owner.cut").write_text(cuts[0] + "\n")
with (out / "owner.log").open("xb") as log:
    owner = subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT)
    (out / "owner.pid").write_text(f"{owner.pid}\n")
    birth = subprocess.check_output(["ps", "-p", str(owner.pid), "-o", "lstart="], text=True).strip()
    (out / "owner.birth").write_text(birth + "\n")
    print(f"Retained Hub owner {owner.pid} started", flush=True)
    status = owner.wait()
(out / "owner.exit").write_text(f"{status}\n")
sys.exit(status)
