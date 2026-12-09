"""🐍️ Independent oracle of the shard-aware measure: argv[1] is the policy schema, stdin {"fold":[events],"aggregate":[rows],"facts":[{aggregate,budgetBytes}]} lists; prints the answers."""
import json
import re
import sys

G = 1 << 30
ID = re.compile(r"^[a-z0-9]{1,12}$")


def closed(e):
    t = e.get("type")
    if not isinstance(e.get("id"), str) or not ID.match(e["id"]) or e.get("atMs", -1) < 0:
        return False
    if t == "retired":
        return True
    if t in ("grown", "shrunk"):
        return e.get("capacityBytes", 0) >= G
    return t == "born" and e.get("capacityBytes", 0) >= G and 0 <= e.get("root", -1) <= 7 and 1 <= len(e.get("key", "")) <= 100 and 1 <= len(e.get("path", "")) <= 200


def fold(events):
    live = {}
    for e in events:
        if not closed(e):
            return {"error": "closed-image-shard-event-required"}
        i = e["id"]
        if e["type"] == "born":
            if i in live and live[i]["key"] != e["key"]:
                return {"error": "image-shard-id-belongs-to"}
            live.setdefault(i, {k: e[k] for k in ("id", "key", "root", "path", "capacityBytes")})
        elif e["type"] in ("grown", "shrunk"):
            if i not in live:
                return {"error": "live-image-shard-required-to-" + ("grow" if e["type"] == "grown" else "shrink")}
            if (e["capacityBytes"] > live[i]["capacityBytes"]) == (e["type"] == "grown") and e["capacityBytes"] != live[i]["capacityBytes"]:
                live[i]["capacityBytes"] = e["capacityBytes"]
        elif live.pop(i, None) is None:
            return {"error": "live-image-shard-required-to-retire"}
    return {"live": live}


def aggregate(rows):
    vol = {}
    for r in rows:
        v = vol.setdefault(r["volume"], [0, None])
        v[0] += max(0, r["capacityBytes"] - r["usedBytes"])
        v[1] = r["hostFreeBytes"] if v[1] is None else min(v[1], r["hostFreeBytes"])
    return {
        "shards": len(rows),
        "capacityBytes": sum(r["capacityBytes"] for r in rows),
        "usedBytes": sum(r["usedBytes"] for r in rows),
        "allocatedBytes": sum(r["allocatedBytes"] for r in rows),
        "slackBytes": sum(max(0, r["allocatedBytes"] - r["usedBytes"]) for r in rows),
        "freeBytes": sum(min(f, h) for f, h in vol.values()),
        "hostFreeBytes": sum(h for _, h in vol.values()),
        "rows": [{"id": r["id"], "freeBytes": min(max(0, r["capacityBytes"] - r["usedBytes"]), vol[r["volume"]][1])} for r in rows],
    }


def facts(f):
    a = f["aggregate"]
    volume = max(1, min(a["capacityBytes"], f["budgetBytes"]) if f["budgetBytes"] > 1 else a["capacityBytes"])
    return {"volumeBytes": volume, "freeBytes": max(0, min(a["freeBytes"], volume - a["usedBytes"]))}


s = json.load(sys.stdin)
json.dump({"fold": [fold(x) for x in s["fold"]], "aggregate": [aggregate(x) for x in s["aggregate"]], "facts": [facts(x) for x in s["facts"]]}, sys.stdout)
