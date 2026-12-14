"""Ends the process tree of one PID started by this lane when its footprint passes a limit: watch.py <pid> <limit MB>; polls every second, ends children first (SIGTERM), never touches another PID."""
import os, signal, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from footprint import tree
root, limit = int(sys.argv[1]), float(sys.argv[2])
while True:
    mb, n, pids = tree(root, True)
    if n == 0: break
    if mb > limit:
        print(f"watch: {root} at {mb:.0f} MB over {limit:.0f}, ended", flush=True)
        for pid in reversed(pids):
            try: os.kill(pid, signal.SIGTERM)
            except ProcessLookupError: pass
        break
    time.sleep(1)
