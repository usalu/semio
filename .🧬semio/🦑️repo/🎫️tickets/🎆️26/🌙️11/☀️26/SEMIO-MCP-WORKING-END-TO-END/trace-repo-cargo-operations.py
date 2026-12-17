#!/usr/bin/env python3
"""🔭 Record the Cargo operation of each descendant of one owned repo run."""
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path


OPERATIONS = "metadata|locate-project|config|fetch|update|build|check|rustc|test|--version"
CARGO = re.compile(r"(?:^|[/ ])cargo(?:\.exe)?\s+((?:-Z\S+\s+)*)(?:" + OPERATIONS + r")(?=\s|$)")
FLAGS = ("--locked", "--offline", "--no-deps", "--unit-graph", "--manifest-path", "--workspace")


def observe(process, log):
    """📇 Read descendant operation names without recording arguments or environment."""
    descendants = {process.pid}
    seen = set()
    start = time.monotonic()
    while process.poll() is None:
        rows = subprocess.check_output(["ps", "-ww", "-axo", "pid=,ppid=,command="], text=True)
        fields = (row.strip().split(maxsplit=2) for row in rows.splitlines())
        processes = [row for row in fields if len(row) == 3 and row[0].isdigit() and row[1].isdigit()]
        for pid, parent, _ in processes:
            if int(parent) in descendants:
                descendants.add(int(pid))
        for pid, parent, command in processes:
            if int(pid) not in descendants or int(pid) in seen:
                continue
            match = CARGO.search(command)
            if match is None:
                continue
            operation = match.group().split()[-1]
            flags = [flag for flag in FLAGS if flag in command.split()]
            seen.add(int(pid))
            log.write(json.dumps({"elapsed": round(time.monotonic() - start, 3),
                                  "pid": int(pid), "parent": int(parent), "operation": operation,
                                  "flags": flags}) + "\n")
            log.flush()
        time.sleep(0.2)


output, trace = (Path(arg) for arg in sys.argv[1:3])
environment = {**os.environ, "SEMIO_MACHINE_STATE_DIRECTORY": sys.argv[3]}
with output.open("w") as stream, trace.open("w") as log:
    with subprocess.Popen(["repo", *sys.argv[4:]], env=environment, stdout=stream, stderr=subprocess.STDOUT) as process:
        observe(process, log)
        status = process.wait()
        log.write(json.dumps({"terminal": status}) + "\n")
sys.exit(status)
