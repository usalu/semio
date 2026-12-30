"""🔭️ How much processor time fseventsd, Spotlight and our own programs really use: differences of the cumulated times, once a minute, with load and free space. Reads only. usage: system-watchers-cpu.py <minutes> <out.jsonl>"""
import collections, json, os, subprocess, sys, time
def seconds(text):
    days, _, rest = text.rpartition("-"); total = 0.0
    for part in rest.split(":"): total = total * 60 + float(part)
    return total + int(days or 0) * 86400
def kind(command):
    name = os.path.basename(command.split(" /")[0].split(" -")[0])
    for key, words in {"fseventsd": ["fseventsd"], "spotlight": ["/mds", "mds_stores", "mdworker", "mdbulkimport", "corespotlightd"], "bun": ["/bun"], "rustc": ["rustc"], "python": ["ython"], "node": ["/node"], "claude": ["laude"], "native repo": ["/repo"], "nfsd": ["nfsd"], "kernel": ["kernel_task"], "security": ["XProtect", "syspolicyd", "trustd", "endpointsecurity"]}.items():
        if any(w in command for w in words): return key
    return "other"
def snapshot():
    rows = {}
    for line in subprocess.run(["ps", "-axo", "pid=,time=,command="], capture_output=True, text=True, errors="replace").stdout.splitlines():
        pid, used, command = (line.split(None, 2) + [""])[:3]; rows[pid] = (seconds(used), kind(command), command)
    return rows
old = snapshot(); last = time.time()
for _ in range(int(sys.argv[1])):
    time.sleep(max(0, last + 60 - time.time())); new = snapshot(); now = time.time(); cores = collections.Counter()
    for pid, (used, group, command) in new.items():
        before = old.get(pid); cores[group] += max(0, used - (before[0] if before and before[2] == command else 0)) / (now - last)
    disk = os.statvfs("/System/Volumes/Data"); row = {"at": time.strftime("%H:%M:%S"), "load": round(os.getloadavg()[0], 1), "free": round(disk.f_bavail * disk.f_frsize / 2**30, 1), "cores": {k: round(v, 2) for k, v in cores.most_common()}}
    open(sys.argv[2], "a").write(json.dumps(row) + "\n"); old, last = new, now
