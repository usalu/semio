import itertools
import json
import math
import sys

"""🎰️ Independent oracle: the pool size for combinations of host memory, free disk, reserve and warm slots, from the policy numbers: min(count, memory share / per-slot memory, warm + cold slots the free disk above the reserve affords), at least the minimum."""
limits = json.loads(sys.argv[1])
out = []
for total, free, reserve, warm in itertools.product([1024, 8192, 16384, 65536, 1048576], [0, 10000, 30000, 200000, 10**9], [0, 15360], [0, 1, 3, 9]):
    memory = math.floor(total * limits["memoryShare"] / limits["perSlot"]["memoryMegabytes"])
    cold = max(0, math.floor((free - reserve) / limits["perSlot"]["diskMegabytes"]))
    size = max(limits["minimum"], min(limits["count"], memory, warm + cold))
    out.append({"host": {"totalMegabytes": total, "freeDiskMegabytes": free, "reserveDiskMegabytes": reserve}, "warm": warm, "size": size})
print(json.dumps(out))
