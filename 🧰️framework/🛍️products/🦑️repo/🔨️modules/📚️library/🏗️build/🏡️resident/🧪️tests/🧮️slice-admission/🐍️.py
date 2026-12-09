"""🐍️ Independent Python oracle (standard library only) of slice read admission and of the cap on concurrent slice reads. Contract modelled, not the implementation: a read starts when nothing runs; otherwise only below the maximum on a host that knows its memory, and when what the running reads hold plus its own need fits `min(host, available + held) - floor` (the whole host without availability, never below zero). The cap is the smaller of the memory share (4096 MB per read) and the core share (2 cores per read), at least 2 and at most 8; an unknown host runs one read, unknown cores leave it to the memory. `python3 🐍️.py` prints the answers of both vector groups."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))


def admits(row):
    if not row["running"]:
        return True
    if row["host"] <= 0 or len(row["running"]) >= row["maximum"]:
        return False
    give = row["host"] if "available" not in row else min(row["host"], row["available"] + row.get("held", 0))
    return sum(row["running"]) + max(0, row["need"]) <= max(0, give - row["floor"])


def cap(row):
    if row["host"] <= 0:
        return 1
    by_memory = row["host"] // 4096
    by_cores = row["cores"] // 2 if row["cores"] > 0 else 8
    return max(2, min(8, by_memory, by_cores))


if __name__ == "__main__":
    print(json.dumps({"admits": [admits(row) for row in FIX["admits"]], "caps": [cap(row) for row in FIX["caps"]]}))
