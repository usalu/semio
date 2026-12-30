"""🛑️ Proof that one SIGINT ends a landing: starts the command, waits for the trigger, sends SIGINT once to its process group (what Ctrl-C does), and reports how long it took to say so and to end, which processes survived, which locks are still held and in what state the overlay records are. Read only apart from the command itself.

Usage: python3 -I stop-proof.py --overlays <folder of overlays> --locks <landing lock root> (--line <regex> | --file <path>) [--after <seconds>] [--within <seconds>] [--pids <file>...] [--spared <file>...] [--no-record] -- <command>...

--pids names files with the pid of a process the command started and that may have left its family (a daemon); --spared names files with the pid of a shared service the command started, which must still run afterwards (the proof ends it then). --no-record is for a command that keeps no overlay record."""
import argparse
import glob
import json
import os
import re
import signal
import subprocess
import sys
import threading
import time

parser = argparse.ArgumentParser()
parser.add_argument("--overlays", required=True)
parser.add_argument("--locks", required=True)
parser.add_argument("--line")
parser.add_argument("--file")
parser.add_argument("--after", type=float, default=0.3)
parser.add_argument("--within", type=float, default=5.0)
parser.add_argument("--pids", action="append", default=[])
parser.add_argument("--spared", action="append", default=[])
parser.add_argument("--no-record", action="store_true")
parser.add_argument("command", nargs=argparse.REMAINDER)
options = parser.parse_args()
command = options.command[1:] if options.command[:1] == ["--"] else options.command


def processes():
    rows = subprocess.run(["ps", "-A", "-o", "pid=,ppid=,pgid=,stat="], capture_output=True, text=True).stdout.split("\n")
    return {int(row.split()[0]): (int(row.split()[1]), int(row.split()[2]), row.split()[3]) for row in rows if row.strip()}


def family(leader):
    table, found = processes(), {leader}
    grown = True
    while grown:
        grown = False
        for pid, (parent, group, _) in table.items():
            if pid not in found and (parent in found or group == leader):
                found.add(pid)
                grown = True
    return found


def alive(pid):
    row = processes().get(pid)
    return row is not None and not row[2].startswith("Z")


started = time.time()
child = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True)
lines, triggered = [], threading.Event()


def read():
    for raw in child.stdout:
        line = raw.decode("utf-8", "replace").rstrip("\n")
        lines.append((time.time(), line))
        print("   |", line[:220], flush=True)
        if options.line and re.search(options.line, line):
            triggered.set()


reader = threading.Thread(target=read, daemon=True)
reader.start()
while not triggered.is_set() and child.poll() is None:
    if options.file and os.path.exists(options.file):
        triggered.set()
    triggered.wait(0.05)
if child.poll() is not None:
    print("FAIL the command ended with", child.returncode, "before the trigger")
    sys.exit(1)
time.sleep(options.after)
services = []
for path in options.spared:
    with open(path, encoding="utf-8") as handle:
        services.append(int(handle.read()))
seen = family(child.pid) - set(services)
for path in options.pids:
    with open(path, encoding="utf-8") as handle:
        seen.add(int(handle.read()))
sent = time.time()
os.killpg(child.pid, signal.SIGINT)
try:
    child.wait(timeout=30)
except subprocess.TimeoutExpired:
    os.killpg(child.pid, signal.SIGKILL)
    child.wait()
ended = time.time() - sent
reader.join(timeout=2)
time.sleep(0.5)
said = next((at - sent for at, line in lines if at >= sent and re.search("Cancelling|Abbruch", line)), None)
survivors = sorted(pid for pid in seen if pid != child.pid and alive(pid))
kept = [pid for pid in services if alive(pid)]
for pid in survivors + kept:
    try:
        os.kill(pid, signal.SIGKILL)
    except OSError:
        pass
def ours(path):
    try:
        with open(os.path.join(path, "pid"), encoding="utf-8") as handle:
            return int(handle.read()) in seen
    except (OSError, ValueError):
        return True


held = [path for path in glob.glob(os.path.join(options.overlays, "*.lock")) if os.path.isdir(path) and ours(path)] + [path for path in glob.glob(os.path.join(options.locks, "landing.lock.*")) if os.path.getmtime(path) >= started - 1]
records = {}
for path in glob.glob(os.path.join(options.overlays, "*.sync.json")):
    if os.path.getmtime(path) < started - 1:
        continue
    with open(path, encoding="utf-8") as handle:
        record = json.load(handle)
    records[os.path.basename(path)] = "closed" if not record.get("open") else "open since the gates" if "gated" in record else "open in the build"
checks = [
    ("said at once that it is cancelling", said is not None and said < 1.0, "%.2f s" % said if said is not None else "never"),
    ("ended within %g s of one SIGINT" % options.within, ended <= options.within, "%.2f s, exit %s" % (ended, child.returncode)),
    ("left no process", not survivors, str(survivors)),
    *([("left the shared service running", kept == services, str(kept))] if services else []),
    ("left no lock of its own", not held, str([os.path.basename(path) for path in held])),
] + ([] if options.no_record else [("left an honest overlay record", bool(records) and all(state == "open since the gates" for state in records.values()), str(records))])
for name, held_up, detail in checks:
    print("PASS" if held_up else "FAIL", name, "-", detail)
sys.exit(0 if all(held_up for _, held_up, _ in checks) else 1)
