"""🐍️ Independent oracle of the host facts: stdin {"df":[text],"measure":[case]}; every answer is derived from the POSIX `df -k -P` rows."""
import json
import sys


def df(text):
    rows = [line for line in text.splitlines()[1:] if line.strip()]
    if not rows:
        return None
    f = rows[0].split()
    if len(f) < 6:
        return None
    try:
        return {"capacityBytes": int(f[-5]) * 1024, "availableBytes": int(f[-3]) * 1024}
    except ValueError:
        return None


def measure(case):
    base = df(case["df"]) if case.get("df") is not None else None
    if base is None:
        return None
    return {"capacityBytes": base["capacityBytes"], "availableBytes": base["availableBytes"], "usedBytes": max(0, base["capacityBytes"] - base["availableBytes"])}


s = json.load(sys.stdin)
json.dump({"df": [df(t) for t in s["df"]], "measure": [measure(c) for c in s["measure"]]}, sys.stdout)
