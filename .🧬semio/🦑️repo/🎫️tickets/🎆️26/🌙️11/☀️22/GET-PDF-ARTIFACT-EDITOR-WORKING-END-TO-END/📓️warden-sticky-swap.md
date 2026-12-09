# Warden sticky swap livelock (2026-12-06)

Root cause: the memory safety law treated absolute swap in use (and compressed+swap) as danger on its own. macOS swap is sticky, so 47 percent swap stayed at danger with normal pressure, and every new repo process was terminated.

Fix (memory-safety/🟦️.ts): swap and backing ceilings reach danger only while memorySafetyActiveV1 (OS pressure not normal, or compressed at its guard ceiling), swapSustained, or quietSeconds < swapSustainedSeconds; otherwise they stop at guard (admissions held, no victims, deficit ignores them). Compressed ceiling stays danger alone. Oracle (🐍️.py) and fixture (🔣️.json, 3 new cases: stale swap, panic, churn) updated; schema texts updated. Also fixed the wrong relative toolchain import in the two peer tests. Warden tests: 70 pass.
