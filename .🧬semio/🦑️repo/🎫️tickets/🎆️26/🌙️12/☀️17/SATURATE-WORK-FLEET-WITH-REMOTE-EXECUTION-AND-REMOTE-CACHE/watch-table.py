#!/usr/bin/env python3
"""Prints one row per ring sample of watch.log: time, offloaded, fell back, infrastructure declines, cache refusals by kind, and the health probe line before it."""
import json, re, sys
rows = open(sys.argv[1]).read().split("== ")
print("time   health(p50/p95/max ms)       offloaded fellback infra queue-timeout | refused: timeout full busy unreachable | workers")
for block in rows[1:]:
    lines = block.strip().split("\n")
    health = next((l for l in lines if l.startswith("plain healthz")), "")
    ring = next((l for l in lines if l.startswith("ring ")), "")
    if not ring: continue
    m = re.search(r"p50 (\d+) p95 (\d+) p99 (\d+) max (\d+)", health)
    j = json.loads(ring[ring.index("{"):])
    t = ring.split()[1]
    print(t, ("%s/%s/%s" % (m.group(1), m.group(2), m.group(4))).ljust(20) if m else "-".ljust(20),
          str(j.get("exec.offload.out", 0)).rjust(6), str(j.get("exec.offload.fellback", 0)).rjust(6), str(j.get("d.infrastructure", 0)).rjust(6), str(j.get("d.queue-timeout", 0)).rjust(6), "|",
          str(j.get("cache.refused.timeout", 0)).rjust(5), str(j.get("cache.refused.full", 0)).rjust(5), str(j.get("cache.refused.busy", 0)).rjust(4), str(j.get("cache.refused.unreachable", 0)).rjust(4), "|", j.get("workers.active"))
