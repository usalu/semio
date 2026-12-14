"""Starts a command detached and records its PID: bg.py <output file> <command...>; the PID goes to pids.txt next to this file (only PIDs started here may be ended by this lane)."""
import os, subprocess, sys
out = sys.argv[1]
p = subprocess.Popen(sys.argv[2:], start_new_session=True, stdout=open(out, "w"), stderr=subprocess.STDOUT)
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "pids.txt"), "a").write(f"{p.pid} {' '.join(sys.argv[2:])[:100]}\n")
print(p.pid)
