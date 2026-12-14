"""🚦 Runs a command under `repo capacity run` and ends only that own process tree at grant plus 20 percent: gate.py <MB> <result json> -- <command...>; records peak footprint (all processes of the tree) and seconds."""
import json, os, signal, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from footprint import tree
mb, out = int(sys.argv[1]), sys.argv[2]
cmd = sys.argv[sys.argv.index("--") + 1:]
p = subprocess.Popen(["repo", "--language=en", "capacity", "run", f"--memory={mb}", "--cpu=1", "--"] + cmd, start_new_session=False)
start, peak, procs, killed, top = time.time(), 0.0, 0, False, []
while p.poll() is None:
    m, n = tree(p.pid)
    if m > peak:
        _, _, pids = tree(p.pid, True)
        top = subprocess.run(["ps", "-o", "pid=,rss=,command=", "-p", ",".join(map(str, pids))], capture_output=True, text=True).stdout.splitlines()
        top = sorted(top, key=lambda l: -int(l.split(None, 2)[1]))[:4]
    peak, procs = max(peak, m), max(procs, n)
    if m > mb * 1.2 and not killed:
        killed = True
        _, _, pids = tree(p.pid, True)
        for q in reversed(pids):
            try: os.kill(q, signal.SIGKILL)
            except ProcessLookupError: pass
    time.sleep(1)
r = {"exit": p.returncode, "peakMB": round(peak), "processes": procs, "seconds": round(time.time() - start), "killedForMemory": killed, "grantMB": mb, "top": [l[:900] for l in top]}
open(out, "w").write(json.dumps(r) + "\n"); print(json.dumps(r))
sys.exit(p.returncode if p.returncode else 0)
