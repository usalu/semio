"""🕐️ Hourly means of chosen metrics of machines since midnight, from their replicated rings (one row a minute). Reads only. Usage: hour-by-hour.py <metric> <machine>... ; without a metric name it lists all."""
import collections, os, struct, sys, time
B = "/Users/Shared/semio-store/v1/origins/"
def rows(o, metric):
    b = open(B + o + "/metrics/t2.ring", "rb").read(); step, count, n, ids, row, data = struct.unpack("<6I", b[8:32]); names = b[64:64 + ids].decode().split("\n")
    if metric not in names: return names
    i, out = names.index(metric), collections.defaultdict(list)
    for k in range(count):
        x = b[data + k * row:data + (k + 1) * row]; t = struct.unpack("<Q", x[:8])[0]; c, lo, hi, total, last = struct.unpack("<I4d", x[8 + 36 * i:44 + 36 * i])
        if c and t / 1000 > time.time() - 15.5 * 3600: out[time.strftime("%H", time.localtime(t / 1000))].append(total / c)
    return out
if len(sys.argv) < 2: print(" ".join(rows("g1-m02", ""))); sys.exit()
for o in sys.argv[2:]:
    r = rows(o, sys.argv[1]); print(f"{o:9}", " ".join(f"{h}:{sum(v)/len(v):.4g}" for h, v in sorted(r.items())))
