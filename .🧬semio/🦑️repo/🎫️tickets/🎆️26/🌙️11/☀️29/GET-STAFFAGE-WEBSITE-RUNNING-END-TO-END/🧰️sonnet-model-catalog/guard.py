"""Ends a process tree whose footprint passes a limit: guard.py <limit MB> <name fragment of the root command>; polls every second."""
import os, signal, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from footprint import tree
limit, fragment = float(sys.argv[1]), sys.argv[2]
me = os.getpid()
while True:
    roots = [int(l.split(None, 1)[0]) for l in subprocess.run(["ps", "-axo", "pid=,command="], capture_output=True, text=True).stdout.splitlines() if fragment in l and "guard.py" not in l and l.split(None, 1)[0] != str(me)]
    if not roots: time.sleep(2); continue
    for r in roots:
        mb, n = tree(r)
        if mb > limit:
            print(f"guard: {r} at {mb:.0f} MB over {limit:.0f}, ended", flush=True)
            subprocess.run(["pkill", "-TERM", "-P", str(r)])
            os.kill(r, signal.SIGKILL)
    time.sleep(1)
