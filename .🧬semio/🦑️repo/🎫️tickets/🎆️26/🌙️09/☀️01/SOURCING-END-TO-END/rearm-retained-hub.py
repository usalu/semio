"""🔁️ Rearm the exact retained Hub observer if its first readiness window expires."""
from pathlib import Path
import json
import re
import subprocess
import sys
import time

TICKET = Path(__file__).resolve().parent
OUTPUT = TICKET / "🗑️generated"
PREFIX = OUTPUT / "presence-hub-retained-cf"
CUT = "cf67610f9b68a92aa12f62230ab3af86ed50c076a1f74346526c71d7dab2414d"

def identity(pid):
    row = subprocess.run(["ps","-p",str(pid),"-o","ppid=","-o","lstart="],capture_output=True,text=True,timeout=5)
    return row.stdout.strip() if row.returncode == 0 else None

def main(first_name, next_name, expected_observer, expected_birth):
    if any(not re.fullmatch(r"hub-retained-cf-[a-z0-9-]+", name) for name in (first_name, next_name)) or first_name == next_name:
        raise ValueError("Exact retained Hub observers required")
    first, next_attempt = (OUTPUT / name for name in (first_name, next_name))
    owner = json.loads(PREFIX.with_suffix(".launch.json").read_bytes())
    supervisor, root = owner["supervisor"], owner["root"]
    assert owner["sourceCutDigest"] == CUT and (supervisor, root) == (46696, 46747)
    assert PREFIX.with_suffix(".owner.pid").read_text().strip() == str(supervisor)
    assert first.with_suffix(".watch.pid").read_text().strip() == expected_observer
    observer_pid = int(expected_observer)
    first_identity = identity(observer_pid)
    assert first_identity and " ".join(first_identity.split()[1:]) == " ".join(expected_birth.split())
    origin = identity(supervisor), identity(root)
    assert all(origin) and origin[1].split()[0] == str(supervisor)
    exit_file = PREFIX.with_suffix(".exit")
    deadline = time.monotonic() + 4 * 3600
    while time.monotonic() < deadline:
        if exit_file.exists() or (identity(supervisor), identity(root)) != origin:
            return 0
        if identity(observer_pid) != first_identity:
            break
        time.sleep(20)
    else:
        raise TimeoutError("Original Hub observer remains active")
    verdicts = [json.loads(row) for row in first.with_suffix(".watch.log").read_text().splitlines() if row.startswith("{")]
    if any(v.get("stage") in ("catalog","users","bilingual") and v.get("ok") is True for v in verdicts):
        return 0
    if not any(v.get("stage") == "refused" and v.get("ok") is False for v in verdicts):
        raise RuntimeError("The original Hub observer did not report a terminal verdict")
    if exit_file.exists() or (identity(supervisor), identity(root)) != origin:
        return 0
    birth = origin[0].split(None, 1)[1]
    command = ["repo","tools","exec","--light","python","--","-B",str(TICKET/"hub-continuation.py"),"--run",next_attempt.name,str(PREFIX.with_suffix(".log")),str(PREFIX.with_suffix(".owner.pid")),str(exit_file),birth]
    with next_attempt.with_suffix(".watch.log").open("xb") as log:
        observer = subprocess.Popen(command,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
    with next_attempt.with_suffix(".watch.pid").open("x") as marker:
        marker.write(f"{observer.pid}\n")
    return 0

if __name__ == "__main__":
    raise SystemExit(main(*sys.argv[1:]))
