import ctypes, json, subprocess, sys, time
libc = ctypes.CDLL("/usr/lib/libSystem.B.dylib")
def ticks():
    info = (ctypes.c_uint * 4)(); count = ctypes.c_uint(4)
    libc.host_statistics(libc.mach_host_self(), 3, ctypes.byref(info), ctypes.byref(count))
    return list(info)
def seconds(text):
    days, _, rest = text.rpartition("-")
    total = 0.0
    for part in rest.split(":"):
        total = total * 60 + float(part)
    return total + 86400 * int(days or 0)
def table():
    out = subprocess.run(["ps", "-Awwo", "pid=,ppid=,time=,rss=,command="], capture_output=True, errors="replace").stdout
    rows = {}
    for line in out.splitlines():
        parts = line.split(None, 4)
        if len(parts) == 5:
            rows[int(parts[0])] = (int(parts[1]), seconds(parts[2]), int(parts[3]), parts[4])
    return rows
duration, output = float(sys.argv[1]), sys.argv[2]
seen, start, first = {}, time.time(), ticks()
while True:
    now = time.time()
    for pid, (ppid, cpu, rss, command) in table().items():
        row = seen.get(pid)
        if row is None or cpu + 0.5 < row["last"]:
            born = now > start + 1
            seen[pid if row is None else f"{pid}@{now}"] = row and dict(row) 
            seen[pid] = {"pid": pid, "ppid": ppid, "command": command, "base": 0.0 if born else cpu, "last": cpu, "rss": rss, "born": born, "first": now, "seen": now}
        else:
            row.update(last=cpu, seen=now, rss=max(rss, row["rss"]))
    if now - start >= duration:
        break
    time.sleep(1)
last = ticks()
delta = [(b - a) & 0xffffffff for a, b in zip(first, last)]
json.dump({"elapsed": time.time() - start, "ticks": {"user": delta[0] / 100, "system": delta[1] / 100, "idle": delta[2] / 100, "nice": delta[3] / 100}, "processes": [r for r in seen.values() if r]}, open(output, "w"))
