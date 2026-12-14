"""Peak resident memory (MB) of a process tree, external oracle processes included: footprint.py <root pid> <out file>; samples every 2 s until the root ends, writes the peak and the number of processes."""
import os, subprocess, sys, time

def tree(root, with_pids=False):
    out = subprocess.run(["ps", "-axo", "pid=,ppid=,rss="], capture_output=True, text=True).stdout.split("\n")
    rows = [tuple(map(int, l.split())) for l in out if l.strip()]
    kids = {}
    for pid, ppid, rss in rows: kids.setdefault(ppid, []).append((pid, rss))
    own = {pid: rss for pid, _, rss in rows}
    seen, stack, total = set(), [root], 0
    while stack:
        p = stack.pop()
        if p in seen or p not in own: continue
        seen.add(p); total += own[p]
        stack += [c for c, _ in kids.get(p, [])]
    return (total / 1024, len(seen), sorted(seen)) if with_pids else (total / 1024, len(seen))

if __name__ == "__main__":
    root, path = int(sys.argv[1]), sys.argv[2]
    peak = procs = 0
    while True:
        mb, n = tree(root)
        if n == 0: break
        peak, procs = max(peak, mb), max(procs, n)
        open(path, "w").write(f'{{"peakMB":{round(peak)},"processes":{procs}}}\n')
        time.sleep(2)
