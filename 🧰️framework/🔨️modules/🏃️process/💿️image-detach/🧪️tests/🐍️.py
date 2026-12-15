"""Independent oracle of the image detach laws: python3 -I oracle.py < vectors.json > result.json (plans by set algebra, plists by plistlib)."""
import json
import plistlib
import re
import sys

GUARDED = [{"owner": "cas-volume", "parent": [".cache", "semio"], "images": {"cas.sparsebundle", "cas.dmg", "cas.migrating.sparsebundle"}, "mounts": {"cas", "cas.next"}}]


def guard(path, kind):
    parts = [p for p in path.split("/") if p]
    for g in GUARDED:
        if parts and parts[-1] in g[kind] and parts[-1 - len(g["parent"]):-1] == g["parent"]:
            return g["owner"]
    return None


def whole(device):
    m = re.fullmatch(r"(/dev/disk[0-9]+)(?:s[0-9]+)*", device)
    return m.group(1) if m else None


def plan(case):
    rows, req, owner = case["rows"], case["request"], case.get("owner")
    bad = lambda path, kind: guard(path, kind) not in (None, owner)
    mount, device = req.get("mount"), req.get("device")
    if bad(req["image"], "images"):
        return {"action": "refuse", "reason": "protected-image"}
    if mount is None and device is None:
        return {"action": "refuse", "reason": "no-target"}
    chosen = None
    if mount is not None:
        if not mount.startswith("/") or mount.startswith("/dev/"):
            return {"action": "refuse", "reason": "not-a-mount"}
        if "root" in req and not mount.startswith(req["root"].rstrip("/") + "/"):
            return {"action": "refuse", "reason": "outside-root"}
        if bad(mount, "mounts"):
            return {"action": "refuse", "reason": "protected-mount"}
        chosen = [i for i, r in enumerate(rows) if mount in r["mounts"]]
        if not chosen:
            return {"action": "refuse", "reason": "unlisted"}
    other = None
    if device is not None:
        disk = whole(device)
        if disk is None:
            return {"action": "refuse", "reason": "not-a-device"}
        if mount is None and not req.get("deviceAttachedByCaller"):
            return {"action": "refuse", "reason": "device-not-own"}
        other = [i for i, r in enumerate(rows) if disk in r["devices"]]
        if not other:
            return {"action": "refuse", "reason": "unlisted"}
    both = chosen if chosen is not None else other
    if any(bad(rows[i]["image"], "images") for i in both):
        return {"action": "refuse", "reason": "protected-image"}
    if chosen is not None and other is not None and set(chosen) != set(other):
        return {"action": "refuse", "reason": "device-reused"}
    if any(rows[i]["image"] != req["image"] for i in both):
        return {"action": "refuse", "reason": "other-image" if chosen is not None else "device-reused"}
    return {"action": "detach", "target": mount if mount is not None else whole(device), "mounts": [m for i in both for m in rows[i]["mounts"]]}


def rows_of(text):
    document = plistlib.loads(text.encode())
    out = []
    for image in document.get("images", []):
        path = image.get("image-path")
        if not path:
            continue
        devices, mounts = [], []
        for entity in image.get("system-entities", []):
            if "dev-entry" in entity:
                disk = whole(entity["dev-entry"]) or entity["dev-entry"]
                if disk not in devices:
                    devices.append(disk)
            if "mount-point" in entity:
                mounts.append(entity["mount-point"])
        out.append({"image": path, "devices": devices, "mounts": mounts})
    return out


def unmount(case):
    req, owner = case["request"], case.get("owner")
    mount = req["mount"]
    if not mount.startswith("/") or mount.startswith("/dev/"):
        return {"action": "refuse", "reason": "not-a-mount"}
    if "root" in req and not mount.startswith(req["root"].rstrip("/") + "/"):
        return {"action": "refuse", "reason": "outside-root"}
    if guard(mount, "mounts") not in (None, owner):
        return {"action": "refuse", "reason": "protected-mount"}
    rows = [r for r in case["table"] if r["mount"] == mount]
    if not rows:
        return {"action": "refuse", "reason": "unlisted"}
    if "device" in req and any(r["device"] != req["device"] for r in rows):
        return {"action": "refuse", "reason": "device-reused"}
    return {"action": "unmount", "target": mount}


def table_of(text):
    out = []
    for line in text.split("\n"):
        m = re.fullmatch(r"(\S+) on (.+) \(([^)]*)\)", line)
        if m:
            out.append({"device": m.group(1), "mount": m.group(2)})
    return out


vectors = json.load(sys.stdin)
json.dump({"plan": [plan(c) for c in vectors["plan"]], "plists": [rows_of(p["text"]) for p in vectors["plists"]], "unmount": [unmount(c) for c in vectors["unmount"]], "busy": [re.search("resource busy", c["text"], re.I) is not None for c in vectors["busy"]], "tables": [table_of(t["text"]) for t in vectors["tables"]]}, sys.stdout)
