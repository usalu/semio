import json, plistlib, re, sys

schema = json.load(open(sys.argv[1], encoding="utf-8"))
policy = schema["definitions"]["Policy"]["const"]
leaked = policy["leakedImages"]
processes = policy["leakedProcesses"]
daemon = policy["staleDaemon"]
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


def decide_process(f):
    if f["self"]: return ("keep", "self")
    if not f["listed"]: return ("keep", "kind-kept")
    if not f["orphaned"] and not f.get("stranded", False): return ("keep", "owner-alive")
    if f["granted"] is None: return ("keep", "grants-unknown")
    if f["granted"]: return ("keep", "granted")
    if not f["identified"]: return ("keep", "identity-unknown")
    if f["ageMs"] < processes["minimumAgeMilliseconds"]: return ("keep", "young")
    if f["kilobytes"] < processes["minimumKilobytes"]: return ("keep", "small")
    return ("remove", "owner-gone" if f["orphaned"] else "capacity-stranded")


def decide_daemon(f):
    if f.get("beat") is None or not f["alive"]: return ("keep", "daemon-absent")
    if f["self"]: return ("keep", "daemon-self")
    if f.get("startOf") is None or abs(f["startOf"] - f["beat"]["startMs"]) > daemon["identityToleranceMilliseconds"]: return ("keep", "daemon-identity-unknown")
    if f["nowMs"] - f["beat"]["startMs"] < daemon["minimumUptimeMilliseconds"]: return ("keep", "daemon-young")
    if not f["attest"]["known"]: return ("keep", "daemon-attest-unknown")
    pending = f["attest"].get("pending")
    if pending is None: return ("keep", "daemon-no-candidate")
    if pending["ok"]: return ("remove", "daemon-candidate-ready")
    if not pending["reason"].startswith(daemon["waitingPrefix"]): return ("keep", "daemon-candidate-fails")
    return ("remove", "daemon-candidate-waiting")


def orphaned(case):
    command = case["command"]
    return case["parent"] <= 1 or command is None or re.search(processes["reapers"], command) is not None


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
    "processes": [dict(zip(("action", "reason"), decide_process(f))) for f in work.get("processes", [])],
    "daemons": [dict(zip(("action", "reason"), decide_daemon(f))) for f in work.get("daemons", [])],
    "orphans": [orphaned(c) for c in work.get("orphans", [])],
    "transitions": [legal(c) for c in work.get("transitions", [])],
    "plists": [plist(t) for t in work.get("plists", [])],
    "losetups": [losetup(t) for t in work.get("losetups", [])],
    "lsofs": [lsof(c) for c in work.get("lsofs", [])],
}))
