import json, plistlib, re, sys

schema = json.load(open(sys.argv[1], encoding="utf-8"))
policy = schema["definitions"]["Policy"]["const"]
leaked = policy["leakedImages"]
work = json.load(sys.stdin)


def decide(f):
    if not f["inside"]: return ("keep", "outside-roots")
    if f["declared"]: return ("keep", "declared-cache-image")
    if f["mounted"] is None: return ("keep", "attach-unknown")
    if f["handles"] is None: return ("keep", "handles-unknown")
    if f["handles"] > 0: return ("keep", "open-handle")
    if f["creator"] == "alive": return ("keep", "creator-alive")
    limit = leaked["creatorGoneAgeMilliseconds"] if f["creator"] == "gone" else leaked["foreignAgeMilliseconds"]
    if f["ageMs"] < limit: return ("keep", "young")
    return ("remove", ("attached-" if f["mounted"] else "") + ("creator-gone" if f["creator"] == "gone" else "foreign-aged"))


def state(case):
    result = case["result"]
    if result is None:
        return "expired" if case["nowMs"] >= case["expiresAtMs"] else "requested"
    if result["state"] in ("done", "refused", "cancelled"): return result["state"]
    return "expired" if case["nowMs"] - result["updatedAtMs"] >= policy["stallMilliseconds"] else result["state"]


def legal(case):
    return case["to"] in policy["transitions"].get(case["from"], [])


def plist(text):
    found = {}
    for image in plistlib.loads(text.encode("utf-8")).get("images", []):
        wholes = [e["dev-entry"] for e in image.get("system-entities", []) if re.fullmatch(r"/dev/disk\d+", e.get("dev-entry", ""))]
        found.setdefault(image["image-path"], [])
        for device in wholes[:1]:
            if device not in found[image["image-path"]]: found[image["image-path"]].append(device)
    return found


def losetup(text):
    found = {}
    for line in text.splitlines():
        line = line.strip()
        if not line: continue
        device, _, rest = line.partition(" ")
        path = rest.strip()
        if path.endswith(" (deleted)"): path = path[: -len(" (deleted)")]
        found.setdefault(path, []).append(device)
    return found


def lsof(case):
    count, pid = 0, None
    for line in case["text"].splitlines():
        if line[:1] == "p": pid = int(line[1:])
        elif line[:1] == "c" and pid != case["self"] and not line[1:].startswith("diskimages"): count += 1
    return count


print(json.dumps({
    "decisions": [dict(zip(("action", "reason"), decide(f))) for f in work.get("decisions", [])],
    "states": [state(c) for c in work.get("states", [])],
    "transitions": [legal(c) for c in work.get("transitions", [])],
    "plists": [plist(t) for t in work.get("plists", [])],
    "losetups": [losetup(t) for t in work.get("losetups", [])],
    "lsofs": [lsof(c) for c in work.get("lsofs", [])],
}))
