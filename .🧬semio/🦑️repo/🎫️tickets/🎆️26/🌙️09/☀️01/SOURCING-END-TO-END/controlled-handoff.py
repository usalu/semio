"""🛑 Fixture-only handoff decision seam; callers must supply independently verified observations."""

from hashlib import sha256

IDS = {"sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"}
LEASE = {"version": 1, "owner": "a1f3bb0jk1n", "variant": "sourcing", "profile": "prototype", "pid": 81747, "port": 58785, "origin": "http://127.0.0.1:58785", "state": "serving", "startedAtMs": 1796494085392}
MARKER = "[dev] sourcing prototype is already served for agent a1f3bb0jk1n at http://127.0.0.1:58785 (pid 81747)"
BIRTH = "Sat Dec  5 15:50:31 2026"


def admissible(e):
    if e.get("exit") != "0\n" or e.get("marker_lines") != [MARKER] or e.get("lease") != LEASE:
        return False
    if e.get("birth") != BIRTH or e.get("child_verified") is not True:
        return False
    old, current, receipt = (e.get(k, {}) for k in ("baseline", "current", "receipt"))
    support = e.get("support")
    if not isinstance(support, str) or len(support) != 64 or any(c not in "0123456789abcdef" for c in support):
        return False
    if any(not isinstance(x, dict) or set(x) != IDS for x in (old, current, receipt)):
        return False
    if any(not isinstance(v, str) or len(v) != 64 or any(c not in "0123456789abcdef" for c in v) for x in (old, current, receipt) for v in x.values()):
        return False
    return all(receipt[k] == sha256((support + current[k]).encode()).hexdigest() for k in IDS) and old["sourcing"] != current["sourcing"]


def handoff(observe, terminate, drained, launch, wait, attempts=60):
    first = observe()
    if not admissible(first) or observe() != first:
        return "refused"
    terminate(LEASE["pid"])
    for _ in range(attempts):
        if drained():
            launch()
            return "launched"
        wait()
    return "drain-exhausted"
