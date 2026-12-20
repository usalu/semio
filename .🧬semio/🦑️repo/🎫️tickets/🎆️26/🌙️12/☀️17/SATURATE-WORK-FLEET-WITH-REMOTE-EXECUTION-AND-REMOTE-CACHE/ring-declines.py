#!/usr/bin/env python3
"""🔎️ Sums the `exec.decline.*` series of the tier-0 ring of each given origin (the last 300 one-second buckets of the replicated metrics): why units of that machine compiled locally."""
import struct, sys
def declines(origin):
    raw = open(f"/Users/Shared/semio-store/v1/origins/{origin}/metrics/t0.ring", "rb").read()
    buckets, metrics, ids_bytes, row_bytes, data_offset = (struct.unpack_from("<I", raw, at)[0] for at in (12, 16, 20, 24, 28))
    ids = [i for i in raw[64:64 + ids_bytes].decode().replace("\x00", "\n").split("\n") if i][:metrics]
    wanted = {name: index for index, name in enumerate(ids) if name.startswith("exec.decline.") or name in ("exec.offload.out", "exec.offload.fellback", "build.units.compiled")}
    totals = dict.fromkeys(wanted, 0.0)
    for n in range(buckets):
        at = data_offset + n * row_bytes
        if struct.unpack_from("<Q", raw, at)[0] == 0: continue
        for name, index in wanted.items():
            totals[name] += struct.unpack_from("<dddd", raw, at + 8 + index * 36 + 4)[2]
    return {name.replace("exec.decline.", "d."): int(value) for name, value in totals.items() if value}
for origin in sys.argv[1:]:
    print(origin, declines(origin))
