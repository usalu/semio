"""Submits `repo fleet run cargo check` on the fleet only, one workspace directory after another: a run that falls back to this machine is stopped with its process group, and a refused one is retried.

Usage: python3 offload-saturation-cargo-check.py <out.jsonl> <log-directory> <memory-megabytes> <attempts> <workspace-directory>...
"""

import json
import os
import signal
import subprocess
import sys
import time
from datetime import datetime, timezone

out, logs, memory, attempts, workspaces = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5:]


def note(**row):
    with open(out, "a", encoding="utf-8") as file:
        file.write(json.dumps({"at": datetime.now(timezone.utc).isoformat(), **row}, ensure_ascii=False) + "\n")


for index, workspace in enumerate(workspaces):
    for attempt in range(attempts):
        log = os.path.join(logs, f"cargo-check-{index}-{attempt}.out")
        started = time.time()
        with open(log, "w", encoding="utf-8") as file:
            process = subprocess.Popen(
                ["repo", "fleet", "run", "--on", "any", f"--memory={memory}", "cargo", "check", workspace],
                stdout=file, stderr=subprocess.STDOUT, start_new_session=True, env={**os.environ, "SEMIO_LANGUAGE": "en"},
            )
        fell_back = False
        while process.poll() is None:
            time.sleep(2)
            with open(log, encoding="utf-8", errors="replace") as file:
                if "running locally instead" in file.read():
                    fell_back = True
                    os.killpg(process.pid, signal.SIGINT)
                    process.wait()
        with open(log, encoding="utf-8", errors="replace") as file:
            lines = [line.strip()[:300] for line in file if line.strip()]
        note(workspace=workspace, attempt=attempt, fellBack=fell_back, exit=process.returncode, seconds=round(time.time() - started), log=log, tail=lines[-4:])
        if not fell_back:
            break
        time.sleep(60)
