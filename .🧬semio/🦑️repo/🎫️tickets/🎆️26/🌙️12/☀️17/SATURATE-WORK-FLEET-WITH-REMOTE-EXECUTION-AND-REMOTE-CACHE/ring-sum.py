#!/usr/bin/env python3
"""Sums, over all given origins, the last 300 one-second buckets of the offload and cache refusal series: one JSON line (compiled, offloaded, fellback, declines by reason, cache refusals by kind, and the number of origins that built something)."""
import json, struct, sys, time
total = {}
active = 0
for origin in sys.argv[1:]:
    try: raw = open(f"/Users/Shared/semio-store/v1/origins/{origin}/metrics/t0.ring", "rb").read()
    except OSError: continue
    buckets, metrics, ids_bytes, row_bytes, data_offset = (struct.unpack_from("<I", raw, at)[0] for at in (12, 16, 20, 24, 28))
    ids = [i for i in raw[64:64 + ids_bytes].decode().replace("\x00", "\n").split("\n") if i][:metrics]
    wanted = {n: i for i, n in enumerate(ids) if n.startswith(("exec.decline.", "cache.refused.", "exec.offload.", "build.units.compiled")) or n == "cache.remote.refused"}
    mine = dict.fromkeys(wanted, 0.0)
    for n in range(buckets):
        at = data_offset + n * row_bytes
        if struct.unpack_from("<Q", raw, at)[0] == 0: continue
        for name, index in wanted.items(): mine[name] += struct.unpack_from("<dddd", raw, at + 8 + index * 36 + 4)[2]
    if mine.get("build.units.compiled", 0) + mine.get("exec.offload.out", 0) > 0: active += 1
    for k, v in mine.items(): total[k] = total.get(k, 0) + v
out = {k.replace("exec.decline.", "d."): int(v) for k, v in total.items() if v}
out["workers.active"] = active
print("ring", time.strftime("%H:%M:%S", time.gmtime()), json.dumps(out))
