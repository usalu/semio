import json, re, sys
from collections import defaultdict
data = json.load(open(sys.argv[1]))
rows = data["processes"]
by = {r["pid"]: r for r in rows}
def chain(r):
    out, seen = [r], set()
    while r["ppid"] in by and r["ppid"] not in seen and r["ppid"] > 1:
        seen.add(r["ppid"]); r = by[r["ppid"]]; out.append(r)
    return out
SIDE = re.compile(r"sidecar/\S*\.ts (\w[\w-]*)")
def own(c):
    m = SIDE.search(c)
    if m: return "sidecar " + m.group(1)
    if " replica run " in c: return "replica daemon"
    if "owner-pool" in c: return "graph owner pool"
    return None
def owner(r):
    line = chain(r)
    cmds = [x["command"] for x in line]
    if any("hubload-sample" in c for c in cmds): return "this measurement"
    for c in cmds:
        o = own(c)
        if o: 
            if o == "replica daemon" and r is not line[cmds.index(c)]:
                return "replica daemon children: " + label(line[cmds.index(c) - 1]["command"])
            return o
    for c in cmds:
        if "GitKraken" in c: return "GitKraken"
        if "claude" in c.lower() and ("Application Support/Claude" in c or "claude-code" in c or c.startswith("claude ") or "/claude " in c): 
            return "Claude sessions and their commands: " + label(r["command"])
        if "Claude.app" in c: return "Claude desktop app: " + label(r["command"])
    c = r["command"]
    if re.match(r"(/System|/usr/libexec|/usr/sbin|/sbin|/Library/Apple)", c): return "macOS: " + c.split()[0].rsplit("/", 1)[-1]
    if ".app/" in c: return "app: " + c.split(".app/")[0].rsplit("/", 1)[-1]
    return "other: " + label(c)
def label(c):
    w = c.split()
    n = w[0].rsplit("/", 1)[-1]
    if n == "git": return "git " + next((a for a in w[1:] if re.fullmatch(r"[a-z-]+", a)), "")
    if n in ("repo", "cargo", "nx"): return n + " " + next((a for a in w[1:] if re.fullmatch(r"[a-z-]+", a)), "")
    if n.startswith(("bun", "node")): return n + " " + next((a.rsplit("/", 1)[-1] for a in w[1:] if "/" in a or a.endswith((".ts", ".js", ".mjs"))), "")
    return n
total = defaultdict(float); count = defaultdict(int); pids = defaultdict(list)
for r in rows:
    cpu = max(0.0, r["last"] - r["base"])
    o = owner(r); total[o] += cpu; count[o] += 1; pids[o].append((cpu, r["pid"], r["rss"]))
e = data["elapsed"]; t = data["ticks"]
busy = t["user"] + t["system"] + t["nice"]
print(f"window {e:.0f} s; host busy {busy/e:.2f} cores (user {t['user']/e:.2f}, system {t['system']/e:.2f}, nice {t['nice']/e:.2f}), idle {t['idle']/e:.2f}; accounted to processes {sum(total.values())/e:.2f}")
for o, c in sorted(total.items(), key=lambda x: -x[1])[:35]:
    top = sorted(pids[o], reverse=True)[0]
    print(f"{c/e:6.2f} cores  {count[o]:5d} procs  peak rss {max(p[2] for p in pids[o])//1024:6d} MB  top pid {top[1]:6d}  {o}")
