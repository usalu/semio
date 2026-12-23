"""🚦️ Independent Python oracle of the lane admission rules (standard library only, no code shared with the TypeScript reference).
usage: 🐍️.py <corpus.json>   prints one verdict list per section as JSON

Rules. Acquire: a free lane of the same workspace and crate set is taken warm (newest first); else, when the request names an owner and a crate set, a lane held by a live process with the same owner, workspace, crate set and flavour is waited for (busy, naming it); else, when the request shares lanes, the newest idle lane of the same origin, workspace and flavour with a known crate set is taken whatever crate set it was built for (kin): a request that keeps no incremental session (share workspace) takes any owner's lane that is not held, a component build (share owner) only its owner's, a held one included; else the pool grows. Copies: lanes of one owner, workspace, crate set and flavour (owner and crate set known, not held, not a product lane) keep one lane: a held one, else a requested one, else the newest; every other idle, unrequested lane is a copy, listed oldest first. Trim: copies first, then least recently used until the bounds hold."""
import json, sys


def newest(l):
    return (-l["lastUsedMs"], l["id"])


def oldest(l):
    return (l["lastUsedMs"], l["id"])


def focus(l):
    return (l.get("workspace", ""), l["crateKey"])


def acquire(case):
    lanes, req = case["lanes"], case["request"]
    free = [l for l in lanes if not l["claimed"] and not l.get("product") and l.get("origin", "") == req.get("origin", "")]
    warm = sorted([l for l in free if focus(l) == focus(req)], key=newest)
    if warm:
        return {"kind": "warm", "id": warm[0]["id"]}
    if req.get("owner") is not None and req["crateKey"] != "":
        for l in lanes:
            if l["claimed"] and not l.get("product") and l.get("owner") == req["owner"] and focus(l) == focus(req) and l.get("flavour") == req.get("flavour"):
                return {"kind": "busy", "id": l["id"]}
    share = req.get("share")
    if share:
        eligible = (lambda l: req.get("owner") is not None and l.get("owner") == req["owner"]) if share == "owner" else (lambda l: not l.get("held"))
        kin = sorted([l for l in free if eligible(l) and l["crateKey"] != "" and l.get("workspace", "") == req.get("workspace", "") and l.get("flavour") == req.get("flavour")], key=newest)
        if kin:
            return {"kind": "kin", "id": kin[0]["id"]}
    return {"kind": "new"}


def duplicates(lanes, requested):
    groups = {}
    for l in lanes:
        if l.get("owner") is not None and l["crateKey"] != "" and not l.get("product") and not l.get("held"):
            groups.setdefault((l["owner"], *focus(l), l.get("flavour", "")), []).append(l)
    victims = []
    for group in groups.values():
        if len(group) < 2:
            continue
        pool = [l for l in group if l["claimed"]] or [l for l in group if l["id"] in requested] or group
        kept = sorted(pool, key=newest)[0]
        victims += [l for l in group if l is not kept and not l["claimed"] and l["id"] not in requested]
    return [l["id"] for l in sorted(victims, key=oldest)]


def trim(case):
    lanes, b, requested = case["lanes"], case["bounds"], case["requested"]
    gone = set(duplicates(lanes, requested))
    out = sorted(gone, key=lambda i: oldest(next(l for l in lanes if l["id"] == i)))
    count = len(lanes) - len(gone)
    total = sum(l["bytes"] or 0 for l in lanes if l["id"] not in gone)
    for l in sorted([l for l in lanes if l["id"] not in gone and not l["claimed"] and l["id"] not in requested and (case["pressure"] or not l.get("recent"))], key=oldest):
        if count <= b["maximumLanes"] and total <= b["quotaBytes"]:
            break
        out.append(l["id"])
        count -= 1
        total -= l["bytes"] or 0
    return out


if __name__ == "__main__":
    c = json.load(open(sys.argv[1]))
    print(json.dumps({
        "acquire": [acquire(x) for x in c["acquire"]],
        "duplicates": [duplicates(x["lanes"], x["requested"]) for x in c["duplicates"]],
        "trim": [trim(x) for x in c["trim"]],
    }))
