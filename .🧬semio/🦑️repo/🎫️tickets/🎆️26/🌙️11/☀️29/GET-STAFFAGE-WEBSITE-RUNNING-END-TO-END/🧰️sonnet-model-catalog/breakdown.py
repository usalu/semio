"""Peak resident memory per process of a tree: breakdown.py <root pid> <out file>; one line per process (pid, peak MB, command start), sampled every second until the root ends."""
import subprocess, sys, time
root, path = int(sys.argv[1]), sys.argv[2]
peak, cmd, total = {}, {}, 0
while True:
    rows = [l.split(None, 3) for l in subprocess.run(["ps", "-axo", "pid=,ppid=,rss=,command="], capture_output=True, text=True).stdout.split("\n") if l.strip()]
    info = {int(r[0]): (int(r[1]), int(r[2]), r[3] if len(r) > 3 else "") for r in rows}
    seen, stack = set(), [root]
    while stack:
        p = stack.pop()
        if p in seen or p not in info: continue
        seen.add(p)
        stack += [q for q, v in info.items() if v[0] == p]
    if not seen: break
    for p in seen:
        peak[p] = max(peak.get(p, 0), info[p][1]); cmd[p] = info[p][2][:90]
    total = max(total, sum(info[p][1] for p in seen))
    open(path, "w").write(f"total {total/1024:.0f} MB\n" + "\n".join(f"{p} {v/1024:.0f} MB {cmd[p]}" for p, v in sorted(peak.items(), key=lambda x: -x[1])[:8]) + "\n")
    time.sleep(1)
