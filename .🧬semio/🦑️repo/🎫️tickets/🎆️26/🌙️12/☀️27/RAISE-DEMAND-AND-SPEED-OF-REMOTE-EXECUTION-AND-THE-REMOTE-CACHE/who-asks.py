"""🕵️ Read only: which program of the hub asks the build cache in vain. Every 5 s the growth of the hub's own counter of misses (one byte a miss) beside the programs that hold connections to the cache; at the end the misses of the intervals with and without each kind of program. Usage, from the checkout root: python3 -I who-asks.py <seconds>"""
import collections, os, re, subprocess, sys, time

COUNTER = ".cache/f/remote-cache-client/ac-misses"
kinds, names, rows = collections.defaultdict(collections.Counter), {}, []


def kind(pid):
    if pid not in names:
        text = subprocess.run(["ps", "-ww", "-o", "command=", "-p", pid], capture_output=True).stdout.decode("utf8", "replace").strip()
        found = re.search(r"owner-pool-waves/(\w{8})|🟦️\.ts (\w+)$|\brepo (\w+ \w+)", text)
        names[pid] = "ended" if not text else "owner pool " + found[1] if found and found[1] else (found[2] or found[3]) if found else text[-50:]
    return names[pid]


end, last = time.time() + float(sys.argv[1]), os.path.getsize(COUNTER)
while time.time() < end:
    begun = time.time()
    out = subprocess.run(["lsof", "-nP", "-w", "-iTCP:6094", "-sTCP:ESTABLISHED"], capture_output=True, text=True).stdout
    held = collections.Counter(kind(match[1]) for match in re.finditer(r"^\S+\s+(\d+).*192\.168\.178\.70:\d+->192\.168\.178\.70:6094", out, re.M))
    time.sleep(max(0, 5 - (time.time() - begun)))
    size = os.path.getsize(COUNTER)
    rows.append((time.strftime("%H:%M:%S"), size - last, dict(held)))
    last = size
for row in rows:
    print(*row)
for name in sorted({name for _, _, held in rows for name in held}):
    with_, without = [n for _, n, held in rows if name in held], [n for _, n, held in rows if name not in held]
    print(f"{name}: with {sum(with_) / max(1, len(with_)):.1f} misses in 5 s ({len(with_)} intervals), without {sum(without) / max(1, len(without)):.1f} ({len(without)})")
