#!/usr/bin/env python3
"""🔎️ Prints the newest buckets of selected metrics of one origin's tier-0 ring (`<store>/v1/origins/<origin>/metrics/t0.ring`, format `🧬️schema/🔣️.json` of the metrics module): per bucket the start time, count and sum."""
import struct, sys, time
origin = sys.argv[1]; names = sys.argv[2].split(","); last = int(sys.argv[3]) if len(sys.argv) > 3 else 12
raw = open(f"/Users/Shared/semio-store/v1/origins/{origin}/metrics/t0.ring", "rb").read()
bucket_ms, buckets, metrics, ids_bytes, row_bytes, data_offset = struct.unpack_from("<IIIIII", raw, 8)[0], struct.unpack_from("<I", raw, 12)[0], struct.unpack_from("<I", raw, 16)[0], struct.unpack_from("<I", raw, 20)[0], struct.unpack_from("<I", raw, 24)[0], struct.unpack_from("<I", raw, 28)[0]
ids = raw[64:64 + ids_bytes].decode().replace("\x00", "\n").split("\n")
ids = [i for i in ids if i][:metrics]
rows = []
for n in range(buckets):
    at = data_offset + n * row_bytes
    stamp = struct.unpack_from("<Q", raw, at)[0]
    if stamp == 0: continue
    slots = {}
    for name in names:
        index = ids.index(name)
        base = at + 8 + index * 36
        count = struct.unpack_from("<I", raw, base)[0]
        _min, _max, _sum, _last = struct.unpack_from("<dddd", raw, base + 4)
        slots[name] = (count, _sum, _max)
    rows.append((stamp, slots))
rows.sort()
print("bucket_ms", bucket_ms, "metrics", len(ids))
for stamp, slots in rows[-last:]:
    print(time.strftime("%H:%M:%S", time.localtime(stamp / 1000)), " ".join(f"{k}=n{v[0]}/sum{v[1]:.0f}/max{v[2]:.0f}" for k, v in slots.items()))

if len(sys.argv) > 4 and sys.argv[4] == "total":
    totals = {name: sum(slots[name][1] for _, slots in rows) for name in names}
    print("total over", len(rows), "buckets", totals)
