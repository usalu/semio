"""🧯 Verify public TeX DAG interruption during registered tool dispatch."""

import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

binary, area = map(Path, sys.argv[1:3])
source = area / "source"
source.mkdir(parents=True, exist_ok=True)
(source / "doc.tex").write_text("\\documentclass{article}\n\\begin{document}\nCancellation check.\n\\end{document}\n")
out, err, receipts = area / "stdout", area / "stderr", area / "receipts"
env = {**os.environ, "SEMIO_TOOL_REPO":str(binary), "SEMIO_LANGUAGE":"en",
       "SEMIO_SOURCE_SNAPSHOT_MODE":"off", "SEMIO_REPO_PROFILE":"1"}
with out.open("wb") as stdout, err.open("wb") as stderr:
    process = subprocess.Popen([binary,"units","run","--for=tex","--root",source,"--receipts",receipts,"--json"],
                               stdout=stdout,stderr=stderr,env=env)
    try:
        deadline = time.monotonic() + 15
        while "units.native-tex-exec.registered-tool" not in err.read_text():
            assert process.poll() is None and time.monotonic() < deadline,err.read_text()
            time.sleep(.005)
        started = time.monotonic()
        process.send_signal(signal.SIGINT)
        status = process.wait(15)
        assert status == 130 and out.stat().st_size == 0 and not receipts.exists(),err.read_text()
        print(json.dumps({"status":status,"settledMilliseconds":round((time.monotonic()-started)*1000),"published":False}))
    finally:
        if process.poll() is None:
            process.terminate()
            try:
                process.wait(10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(5)
