#!/usr/bin/env python3
"""🔎 Record the issued launcher identities of one local verification process tree."""
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path


def process_rows():
    if os.name == "nt":
        rows = subprocess.check_output(
            ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
             "ConvertTo-Json -InputObject @(Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId,CommandLine) -Compress"],
            text=True, errors="replace",
        )
        return [
            (row["ProcessId"], row["ParentProcessId"], row.get("CommandLine") or "")
            for row in json.loads(rows)
        ]
    rows = subprocess.check_output(
        ["ps", "-axo", "pid=,ppid=,command="], text=True, errors="replace"
    )
    processes = []
    for row in rows.splitlines():
        parts = row.split(maxsplit=2)
        if len(parts) == 3 and all(part.isdecimal() for part in parts[:2]):
            pid, parent = map(int, parts[:2])
            processes.append((pid, parent, parts[2]))
    return processes


def descendants(root):
    pending = {}
    for pid, parent, command in process_rows():
        pending.setdefault(parent, []).append((pid, command))
    parents = [root]
    for parent in parents:
        for pid, command in pending.get(parent, ()):
            parents.append(pid)
            yield parent, pid, command


def identities(root):
    for parent, pid, command in descendants(root):
        loader = re.search(r'[\\/]([0-9a-f]{64})\.loader\.js"?\s+"?([0-9a-f]{64})', command)
        role = re.search(r"--semio-role=([a-z-]+)", command)
        operation = re.search(
            r"\b(dependencies ensure|dev mcp stdio os)\b", command
        )
        if loader or role or operation:
            yield {
                "parentPid": parent,
                "pid": pid,
                "loader": loader[1] if loader else None,
                "entry": loader[2] if loader else None,
                "role": role[1] if role else None,
                "operation": operation[1] if operation else None,
            }


def main():
    if len(sys.argv) < 4 or sys.argv[2] != "--":
        raise SystemExit("usage: launcher-generation-trace.py TRACE -- COMMAND [ARG ...]")
    target = Path(sys.argv[1]).resolve()
    generated = Path(__file__).resolve().parent / "🗑️generated"
    if not target.is_relative_to(generated):
        raise SystemExit("trace must stay in the ticket generated folder")
    with target.open("x", encoding="utf-8", buffering=1) as trace:
        child = subprocess.Popen(sys.argv[3:])
        observed = set()
        try:
            while child.poll() is None:
                for record in identities(child.pid):
                    serialized = json.dumps(record, sort_keys=True)
                    if serialized not in observed:
                        observed.add(serialized)
                        trace.write(serialized + "\n")
                time.sleep(0.2)
        finally:
            if child.poll() is None:
                child.terminate()
            status = child.wait()
        trace.write(json.dumps({"launcherPid": child.pid, "exitCode": status}) + "\n")
        return status


if __name__ == "__main__":
    sys.exit(main())
