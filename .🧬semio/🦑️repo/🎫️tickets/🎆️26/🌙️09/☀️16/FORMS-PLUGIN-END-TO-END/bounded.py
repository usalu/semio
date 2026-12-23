"""⏱️ Runs a command for at most the given seconds, then kills its whole process tree, also the process groups `repo` detaches: bounded.py <seconds> <command>..."""
import os, signal, subprocess, sys

def tree(root):
    rows = [tuple(map(int, line.split())) for line in subprocess.run(["ps", "-axo", "pid=,ppid="], capture_output=True, text=True, check=True).stdout.splitlines()]
    found = [root]
    for parent in found: found += [pid for pid, ppid in rows if ppid == parent]
    return found

signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
child = subprocess.Popen(sys.argv[2:], start_new_session=True)
try: sys.exit(child.wait(float(sys.argv[1])))
except subprocess.TimeoutExpired: print(" 1 fail\n(stopped at the time limit)", flush=True)
finally:
    if child.returncode is None:
        for pid in tree(child.pid):
            try: os.kill(pid, signal.SIGKILL)
            except ProcessLookupError: pass
