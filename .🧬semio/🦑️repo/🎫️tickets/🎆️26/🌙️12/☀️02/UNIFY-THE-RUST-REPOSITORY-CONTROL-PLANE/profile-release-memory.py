"""📈 Measure the admitted Cargo process tree without changing compiler or profile arguments."""
import argparse
import json
import os
from pathlib import Path
import re
import resource
import signal
import subprocess
import sys
import time


def sample(root):
    own = {root}
    snapshot = subprocess.run(['/bin/ps', '-axo', 'pid=,ppid=,rss=,command='], check=True, text=True, capture_output=True).stdout
    rows = {}
    for row in snapshot.splitlines():
        parts = row.strip().split(maxsplit=3)
        if len(parts) != 4 or not all(item.isdigit() for item in parts[:3]):
            continue
        pid, parent, rss = map(int, parts[:3])
        rows[pid] = parent, rss, parts[3]
    while True:
        expanded = own | {pid for pid, row in rows.items() if row[0] in own}
        if expanded == own:
            break
        own = expanded
    results = []
    for pid in sorted(own & rows.keys()):
        _, rss, command = rows[pid]
        executable = Path(command.split(maxsplit=1)[0]).name
        crate = re.search(r'(?:^|\s)--crate-name\s+([a-zA-Z0-9_]+)', command)
        results.append({'pid': pid, 'type': executable, 'rssKiB': rss, 'crate': crate[1] if crate else None})
    return results


parser = argparse.ArgumentParser()
parser.add_argument('--ceiling-kib', type=int)
parser.add_argument('log', type=Path)
parser.add_argument('command', nargs=argparse.REMAINDER)
options = parser.parse_args()
if options.command[:1] == ['--']:
    options.command.pop(0)
if not options.command or (options.ceiling_kib is not None and options.ceiling_kib <= 0):
    parser.error('a command and positive optional RSS ceiling are required')
child = subprocess.Popen(options.command, start_new_session=True)

def stop(signum, _):
    if child.poll() is None:
        os.killpg(child.pid, signum)

for sig in (signal.SIGINT, signal.SIGTERM):
    signal.signal(sig, stop)
started = time.monotonic()
limit_at = None
with options.log.open('w') as stream:
    while child.poll() is None:
        rows = sample(child.pid)
        now = time.monotonic()
        resident = sum(row['rssKiB'] for row in rows)
        print(json.dumps({'seconds': round(now - started, 3), 'rssKiB': resident, 'processes': rows}), file=stream, flush=True)
        if limit_at is None and options.ceiling_kib is not None and resident >= options.ceiling_kib:
            limit_at = now
            print(json.dumps({'ceilingKiB': options.ceiling_kib, 'observedKiB': resident, 'action': 'interrupt'}), file=stream, flush=True)
            stop(signal.SIGTERM, None)
        elif limit_at is not None and now - limit_at >= 2:
            stop(signal.SIGKILL, None)
        time.sleep(0.25)
    resident = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    print(json.dumps({'terminal': child.returncode, 'seconds': round(time.monotonic() - started, 3), 'maximumChildKiB': resident // 1024 if sys.platform == 'darwin' else resident}), file=stream)
sys.exit(125 if limit_at is not None else (child.returncode if child.returncode >= 0 else 128 - child.returncode))
