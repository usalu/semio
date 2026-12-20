#!/usr/bin/env python3
"""Sums every series whose name contains any of the given words in the t0 ring of each origin (last 300 s). Usage: ring-series.py word[,word] origin..."""
import struct, sys
words = sys.argv[1].split(",")
for origin in sys.argv[2:]:
    try: raw = open(f"/Users/Shared/semio-store/v1/origins/{origin}/metrics/t0.ring", "rb").read()
    except OSError: continue
    buckets, metrics, ids_bytes, row_bytes, data_offset = (struct.unpack_from("<I", raw, at)[0] for at in (12, 16, 20, 24, 28))
    ids = [i for i in raw[64:64 + ids_bytes].decode().replace("\x00", "\n").split("\n") if i][:metrics]
    wanted = {n: i for i, n in enumerate(ids) if any(w in n for w in words)}
    tot = dict.fromkeys(wanted, 0.0)
    for n in range(buckets):
        at = data_offset + n * row_bytes
        if struct.unpack_from("<Q", raw, at)[0] == 0: continue
        for name, index in wanted.items(): tot[name] += struct.unpack_from("<dddd", raw, at + 8 + index * 36 + 4)[2]
    print(origin, {k: int(v) for k, v in tot.items() if v})
