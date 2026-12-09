"""🐍️ Independent oracle of the host facts: argv[1] is the policy schema, stdin {"df":[text],"info":[{plist,mount,realMount,capacityBytes}],"measure":[case]}; plistlib reads the property lists."""
import json
import plistlib
import sys

policy = json.load(open(sys.argv[1], encoding="utf8"))["definitions"]["Policy"]["const"]["host"]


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


def info(case):
    d = plistlib.loads(case["plist"].encode())
    used = d.get(policy["volumeUsedKey"])
    ok = (
        case["capacityBytes"] > 0
        and d.get(policy["mountPointKey"]) in (case["mount"], case["realMount"])
        and d.get(policy["filesystemTypeKey"]) == policy["darwinFilesystemType"]
        and isinstance(used, int)
        and 0 < used <= case["capacityBytes"]
    )
    return {"used": used if ok else None, "containerFree": d.get(policy["containerFreeKey"])}


def measure(case):
    base = df(case["df"]) if case.get("df") is not None else None
    if base is None:
        return None
    fallback = max(0, base["capacityBytes"] - base["availableBytes"])
    used, container = fallback, None
    if case["darwin"] and case.get("info") is not None:
        r = info({"plist": case["info"], "mount": case["mount"], "realMount": case["mount"], "capacityBytes": base["capacityBytes"]})
        used = r["used"] if r["used"] is not None else fallback
        container = r["containerFree"]
    return {"capacityBytes": base["capacityBytes"], "availableBytes": base["availableBytes"], "usedBytes": used, "containerFreeBytes": container}


s = json.load(sys.stdin)
json.dump({"df": [df(t) for t in s["df"]], "info": [info(c) for c in s["info"]], "measure": [measure(c) for c in s["measure"]]}, sys.stdout)
