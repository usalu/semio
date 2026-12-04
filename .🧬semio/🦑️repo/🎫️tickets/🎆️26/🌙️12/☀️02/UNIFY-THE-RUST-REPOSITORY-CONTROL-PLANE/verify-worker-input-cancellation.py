"""🎛️ Verify the public worker transport with an open, unfinished stdin frame."""
import json
from pathlib import Path
import signal
import subprocess
import sys
import time

binary, schema = map(Path, sys.argv[1:3])
policy = json.loads(schema.read_text())["definitions"]["Policy"]["const"]
mode = sys.argv[3]
cases = json.loads((schema.parents[1] / "🧪️tests/input-transport.json").read_text())
case = next(row for row in cases if row["action"] == mode)
warm = subprocess.run([binary, policy["argument"]], input=b"{}", capture_output=True, timeout=10)
assert warm.returncode == 2 and not warm.stdout
worker = subprocess.Popen([binary, policy["argument"]], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
started = time.monotonic()
try:
    worker.stdin.write(case["prefix"].encode())
    worker.stdin.flush()
    if not case["keepInputOpen"]:
        worker.stdin.close()
    if mode == "interrupt":
        time.sleep(1.0)
        worker.send_signal(signal.SIGINT)
        limit = 1
    else:
        limit = policy["maximumMilliseconds"] / 1000 + 1
    code = worker.wait(timeout=limit)
    assert code == case["exit"] and not worker.stdout.read(), (code, case)
    print(mode, code, round(time.monotonic() - started, 3))
finally:
    if worker.poll() is None:
        worker.kill()
    worker.wait()
