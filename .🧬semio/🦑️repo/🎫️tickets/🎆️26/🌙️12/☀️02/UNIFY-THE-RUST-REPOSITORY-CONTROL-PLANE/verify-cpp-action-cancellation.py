"""🧯 Cancel the public native C++ action and verify no receipt is published."""

import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

binary, fixture, result = map(Path, sys.argv[1:4])
mode = sys.argv[4] if len(sys.argv)>4 else "exec"
assert mode in ("exec", "run")
result.mkdir(parents=True, exist_ok=True)
if mode == "run":
    args = ["run", "--for=cpp", "--root", fixture / "src", "--only=cpp:front", "--receipts", result / "out", "--json"]
    checkpoint = "Units: planning C/C++ targets"
else:
    spec = next((fixture / "spec").glob("unit-cpp-core-*.json"))
    args = ["exec", "--root", fixture / "src", "--spec", spec, "--out-root", result / "out"]
    checkpoint = "units.native-cpp-exec.registered-tool"
stdout, stderr = result / "stdout", result / "stderr"
environment = {**os.environ, "SEMIO_TOOL_REPO": str(binary), "SEMIO_LANGUAGE": "en",
               "SEMIO_SOURCE_SNAPSHOT_MODE": "off", "SEMIO_REPO_PROFILE": "1"}
with stdout.open("wb") as out, stderr.open("wb") as err:
    process = subprocess.Popen([binary, "units", *args],
                               env=environment, stdout=out, stderr=err)
    try:
        deadline = time.monotonic() + 15
        while checkpoint not in stderr.read_text():
            assert process.poll() is None and time.monotonic() < deadline, stderr.read_text()
            time.sleep(0.01)
        started = time.monotonic()
        process.send_signal(signal.SIGINT)
        status = process.wait(timeout=10)
        assert status == 130 and stdout.stat().st_size == 0 and not (result / "out").exists(), stderr.read_text()
        print(json.dumps({"status": status, "settledMilliseconds": round((time.monotonic()-started)*1000), "published": False}))
    finally:
        if process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
