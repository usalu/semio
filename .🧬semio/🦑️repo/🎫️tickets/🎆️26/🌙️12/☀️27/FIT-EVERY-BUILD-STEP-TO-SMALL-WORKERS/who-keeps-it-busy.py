"""🔥️ Which groups of processes use this machine's processors in one minute, short-lived ones included. Reads only. Usage: who-keeps-it-busy.py [seconds]"""
import collections, os, re, subprocess, sys, time
SECONDS = float(sys.argv[1]) if len(sys.argv) > 1 else 60
def snap():
    out = {}
    for line in subprocess.run(["ps", "-Awwo", "pid=,ppid=,rss=,time=,command="], capture_output=True, text=True, errors="replace").stdout.splitlines():
        part = line.split(None, 4)
        if len(part) == 5:
            t = 0.0
            for x in part[3].replace("-", ":").split(":"): t = t * 60 + float(x)
            out[int(part[0])] = (int(part[1]), int(part[2]), t, part[4])
    return out
first = {p: v[2] for p, v in snap().items()}; seen = {}; start = time.time()
while time.time() - start < SECONDS:
    for p, v in snap().items():
        old = seen.get(p); seen[p] = v if not (old and v[3].startswith("(")) else (v[0], v[1], v[2], old[3])
    time.sleep(1)
span = time.time() - start
def group(p):
    chain, q = [], p
    while q in seen and q > 1 and len(chain) < 12: chain.append(seen[q][3]); q = seen[q][0]
    if not chain: return "macOS: launchd"
    own, text = chain[0], " | ".join(chain)
    for name in ("fseventsd", "nfsd", "WindowServer", "nesessionmanager", "mds_stores", "/mds", "mdworker"):
        if name in own[:200]: return "macOS: " + name.strip("/")
    if "denied_by_claude_desktop" in own or ("git" in own[:30] and "Claude Helper" in text): return "Claude app: git for its diff view"
    if "replica run" in own: return "our sync"
    if "graph-server" in text: return "our graph refresh"
    m = re.search(r"sidecar/\S*\.ts (\w+)|sidecar\S* (cache|scheduler|pool|agent|ready)\b", own)
    if m: return "our service: " + (m.group(1) or m.group(2))
    m = re.search(r"/([A-Z][A-Z0-9-]{18,})/", text)
    if m: return "ticket " + m.group(1)[:40]
    m = re.search(r"/Applications/([^/]+)\.app", text)
    if "claude.app/Contents/MacOS/claude" in text: return "Claude sessions and what they run"
    return "app: " + m.group(1) if m else "other: " + os.path.basename(own.split()[0])[:30]
used, count, memory = collections.Counter(), collections.Counter(), collections.Counter()
for p, v in seen.items(): g = group(p); used[g] += max(0, v[2] - first.get(p, 0)); count[g] += p not in first; memory[g] += v[1] / 1024
print(f"{span:.0f} s, load {os.getloadavg()[0]:.0f}, all counted {sum(used.values())/span:.1f} cores of {os.cpu_count()} (kernel_task and very short processes missing)")
for g, t in used.most_common(16): print(f"{t/span*100:6.0f}%  new {count[g]:4d}  {g}")
