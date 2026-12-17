"""🧪 Keep the executable from an owned official Raster case for bounded scenario replay."""
from argparse import ArgumentParser
import json
from pathlib import Path
import re
import shutil
import subprocess
import time

parser = ArgumentParser()
parser.add_argument("run")
options = parser.parse_args()
assert re.fullmatch(r"[a-zA-Z0-9-]+", options.run)
ticket = Path(__file__).parent
run = Path(".cache/f/runs") / options.run
cases = Path(".cache/b/o/m/tests/e2885f2bbe3d7a8b08e328b9")
compiler = Path(".cache/b/r/m/u/l/pd6105/t-ce555540/debug/host")
launcher_pid = int(options.run.split("-")[1])
run_started = (run / "run.json").stat().st_mtime
seen_case = None
deadline = time.monotonic() + 1200
while time.monotonic() < deadline:
    process = subprocess.run(["/bin/ps", "-axo", "pid=,ppid=,command="], check=True, capture_output=True, text=True)
    by_pid = {int(pid): (int(parent), command)
              for pid, parent, command in (row.split(None, 2) for row in process.stdout.splitlines())}
    for pid, (parent, command) in by_pid.items():
        candidate = re.search(r"/tests/e2885f2bbe3d7a8b08e328b9/([0-9a-f]{16})/hosts/", command)
        if candidate is None or "cargo build" not in command:
            continue
        parents = {pid}
        while parent in by_pid and parent not in parents:
            parents.add(parent)
            parent = by_pid[parent][0]
        if launcher_pid in parents:
            seen_case = cases / candidate[1]

    if seen_case and compiler.is_file():
        stat = compiler.stat()
        if stat.st_mtime >= run_started and stat.st_size >= 2**20:
            with compiler.open("rb") as binary:
                magic = binary.read(4)
            if magic in (b"\xcf\xfa\xed\xfe", b"\xfe\xed\xfa\xcf"):
                output = ticket / "🗑️generated" / "native-host-replay" / options.run
                output.mkdir(parents=True, exist_ok=True)
                retained = output / "host"
                shutil.copy2(compiler, retained)
                assert retained.stat().st_size == stat.st_size
                (output / "case.json").write_text(json.dumps({"case": str(seen_case), "host": str(retained)}, ensure_ascii=False))
                print("Verified owned subject host", seen_case, retained, flush=True)
                break

    if json.loads((run / "run.json").read_bytes())["state"] != "running":
        raise RuntimeError(f"Case completed before its executable was preserved ({seen_case})")
    time.sleep(2)
else:
    raise TimeoutError("No matching case host became available")
