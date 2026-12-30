"""🚦️ How long each machine reported memory pressure "warn" or "critical" since midnight, from its replicated metrics (one row a minute). Reads only."""
import os, struct, time
B = "/Users/Shared/semio-store/v1/origins/"; day = time.localtime(); start = time.mktime((day.tm_year, day.tm_mon, day.tm_mday, 0, 0, 0, 0, 0, -1)) * 1000
print("machine    minutes  warn-share  critical  longest run at warn or above  free median")
for o in sorted(os.listdir(B)):
    try: b = open(B + o + "/metrics/t2.ring", "rb").read()
    except OSError: continue
    if b[:4] != b"SMRG": continue
    step, count, n, ids, row, data = struct.unpack("<6I", b[8:32]); names = b[64:64 + ids].decode().split("\n"); at = lambda name: names.index(name); rows = []
    for k in range(count):
        x = b[data + k * row:data + (k + 1) * row]; t = struct.unpack("<Q", x[:8])[0]
        if t < start or x[:8] != x[-8:]: continue
        g = lambda i: struct.unpack("<I4d", x[8 + 36 * i:44 + 36 * i])
        p, a = g(at("host.memory.pressure")), g(at("host.memory.available"))
        if p[0]: rows.append((t, p[3] / p[0], p[2], a[3] / max(1, a[0])))
    if len(rows) < 30: print(f"{o:10} only {len(rows)} rows"); continue
    rows.sort(); run = best = 0; last = 0
    for t, mean, top, _ in rows: run = run + 1 if mean >= .5 and t - last <= 120000 else int(mean >= .5); best = max(best, run); last = t
    free = sorted(r[3] for r in rows)[len(rows) // 2]
    print(f"{o:10} {len(rows):6}  {sum(r[1] >= .5 for r in rows) / len(rows) * 100:8.0f} %  {sum(r[2] >= 2 for r in rows):7}  {best:8} min  {free / 2**30 if free > 1e7 else free:10.1f}")
