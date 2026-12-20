#!/usr/bin/env python3
"""🐍️ Independent oracle of the shared worktree replica: a second implementation, in Python's standard library only, of the journal fold and of the worktree comparison. It shares no code with `../🟦️.ts`; the TypeScript tests run both on the same scenarios and require that they agree.

usage: python3 -I oracle.py sync FILE                   prints true when FILE is missing or enabled, false when the switch is off
       python3 -I oracle.py fold FIXTURE                  replays the fold vectors of FIXTURE; exit 1 on the first disagreement
       python3 -I oracle.py compare STORE WORKTREE [PATTERN ...]
                                                          folds the journal below STORE/v1 (newest snapshot, then every event after it)
                                                          and compares the shared files of WORKTREE with the folded manifest; PATTERN
                                                          names are fnmatch-ed against every path component; exit 1 on drift
"""
import fnmatch
import hashlib
import json
import os
import re
import sys

HLC = re.compile(r"^[0-9]{13}-[0-9]{6}-[a-z0-9][a-z0-9-]{0,39}$")


def entry(event):
    if event["operation"] == "put":
        return {"hlc": event["hlc"], "operation": "put", "sha256": event["sha256"], "bytes": event["bytes"], "executable": event["executable"]}
    if event["operation"] == "link":
        return {"hlc": event["hlc"], "operation": "link", "target": event["target"]}
    return {"hlc": event["hlc"], "operation": "delete"}


def fold(manifest, events):
    for event in events:
        current = manifest.get(event["path"])
        if current is None or event["hlc"] > current["hlc"]:
            manifest[event["path"]] = entry(event)
    return manifest


def read_json(path):
    with open(path, "r", encoding="utf-8") as handle:
        return json.load(handle)


def segment_events(path, start, limit):
    with open(path, "rb") as handle:
        handle.seek(start)
        data = handle.read() if limit is None else handle.read(max(0, limit - start))
    end = data.rfind(b"\n")
    if end < 0:
        return [], start
    lines = data[: end + 1].split(b"\n")
    return [json.loads(line.decode("utf-8")) for line in lines if line], start + end + 1


def newest_snapshot(root):
    found = []
    base = os.path.join(root, "snapshots")
    if os.path.isdir(base):
        for origin in os.listdir(base):
            folder = os.path.join(base, origin)
            for name in os.listdir(folder) if os.path.isdir(folder) else []:
                if name.endswith(".json") and HLC.match(name[:-5]):
                    found.append((name[:-5], os.path.join(folder, name)))
    for hlc, path in sorted(found, reverse=True):
        try:
            value = read_json(path)
            if value["hlc"] == hlc:
                return value
        except (OSError, ValueError, KeyError):
            continue
    return None


def fold_store(store):
    root = os.path.join(store, "v1")
    snapshot = newest_snapshot(root)
    manifest = dict(snapshot["manifest"]) if snapshot else {}
    cursors = snapshot["cursors"] if snapshot else {}
    origins = os.path.join(root, "origins")
    for origin in sorted(os.listdir(origins)) if os.path.isdir(origins) else []:
        head_path = os.path.join(origins, origin, "head.json")
        if not os.path.isfile(head_path):
            continue
        head = read_json(head_path)
        start = cursors.get(origin, {"segment": 0, "bytes": 0})
        for segment in range(start["segment"], head["segment"] + 1):
            path = os.path.join(origins, origin, "segments", "%012d.jsonl" % segment)
            begin = start["bytes"] if segment == start["segment"] else 0
            limit = head["bytes"] if segment == head["segment"] else None
            events, _ = segment_events(path, begin, limit)
            fold(manifest, events)
    return manifest


def git_private(path):
    parts = path.split("/")
    if not parts or parts[0] != ".git":
        return False
    rest = parts[1:]
    if not rest:
        return False
    name = rest[-1]
    if name.endswith(".lock") or name.startswith("tmp_"):
        return True
    if rest[0] in ("worktrees", "sequencer", "rebase-merge", "rebase-apply"):
        return True
    return "/".join(rest) in ("info/exclude", "COMMIT_EDITMSG", "MERGE_MSG", "SQUASH_MSG", "FETCH_HEAD", "ORIG_HEAD", "MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "REBASE_HEAD", "BISECT_LOG", "AUTO_MERGE")


def ignored(path, patterns):
    parts = path.split("/")
    if parts[:2] == [".cache", "f"] or ".git" in parts[1:]:
        return True
    if parts and parts[0] == ".git":
        return git_private(path)
    return any(fnmatch.fnmatchcase(part, pattern) for part in parts for pattern in patterns)


def tree(worktree, patterns):
    found = {}
    for folder, directories, files in os.walk(worktree):
        relative = os.path.relpath(folder, worktree).replace(os.sep, "/")
        relative = "" if relative == "." else relative
        directories[:] = [d for d in directories if not ignored((relative + "/" + d).lstrip("/"), patterns)]
        for name in files + [d for d in os.listdir(folder) if os.path.islink(os.path.join(folder, d))]:
            path = (relative + "/" + name).lstrip("/")
            if not ignored(path, patterns):
                found[path] = os.path.join(folder, name)
    return found


def compare(store, worktree, patterns):
    manifest = fold_store(store)
    local = tree(worktree, patterns)
    drift = []
    shared = {path: item for path, item in manifest.items() if item["operation"] != "delete" and not ignored(path, patterns)}
    for path in sorted(shared):
        want = shared[path]
        if path not in local:
            drift.append({"path": path, "kind": "missing-local"})
            continue
        full = local[path]
        if want["operation"] == "link":
            if not os.path.islink(full) or os.readlink(full) != want["target"]:
                drift.append({"path": path, "kind": "target"})
            continue
        data = b"" if os.path.islink(full) else open(full, "rb").read()
        if os.path.islink(full) or hashlib.sha256(data).hexdigest() != want["sha256"]:
            torn = want.get("bytes", 0) > 0 and len(data) == want["bytes"] and data.count(0) == len(data)
            drift.append({"path": path, "kind": "torn" if torn else "content"})
        elif os.name != "nt" and bool(os.stat(full).st_mode & 0o111) != want["executable"]:
            drift.append({"path": path, "kind": "executable"})
    for path in sorted(set(local) - set(shared)):
        drift.append({"path": path, "kind": "extra-local"})
    return {"ok": not drift, "entries": len(shared), "drift": drift}


def sync_enabled(path):
    if not os.path.isfile(path):
        return True
    value = json.load(open(path, encoding="utf8"))
    if not isinstance(value, dict) or not {"version", "enabled"} <= set(value) <= {"version", "enabled", "intent"} or value.get("version") != 1 or not isinstance(value.get("enabled"), bool) or value.get("intent", "deliberate") not in ("deliberate", "temporary"):
        raise ValueError("closed sync switch")
    return value["enabled"]


def repair(trigger, applied, disk, policy):
    return [path for path in applied if path not in disk and policy[trigger]["restoreAbsent"]]


def inbound_yields(elapsed, slice_ms, pending):
    return pending and elapsed >= slice_ms


def publish_lag(pending_since, now, lag):
    return pending_since is not None and now - pending_since >= lag


def stamp(line, at_ms):
    if line == "":
        return line
    import datetime
    at = datetime.datetime.fromtimestamp(at_ms // 1000, datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S") + ".%03dZ" % (at_ms % 1000)
    if line.startswith("{") and line.endswith("}"):
        return '{"at":"%s",%s' % (at, line[1:])
    return "%s %s" % (at, line)


def main(argv):
    if len(argv) >= 3 and argv[1] == "sync":
        print("true" if sync_enabled(argv[2]) else "false")
        return 0
    if len(argv) >= 3 and argv[1] == "fold":
        for vector in read_json(argv[2])["folds"]:
            manifest = fold({}, vector["events"])
            if manifest != vector["manifest"]:
                print(json.dumps({"ok": False, "vector": vector["name"], "manifest": manifest}))
                return 1
        print(json.dumps({"ok": True}))
        return 0
    if len(argv) >= 3 and argv[1] == "schedule":
        table = read_json(argv[2])["schedule"]
        bad = [v["name"] for v in table["yields"] if inbound_yields(v["elapsed"], v["slice"], v["pending"]) != v["expected"]]
        bad += [v["name"] for v in table["lags"] if publish_lag(v["pendingSince"], v["now"], v["lag"]) != v["expected"]]
        bad += [v["name"] for v in table["stamps"] if stamp(v["line"], v["atMs"]) != v["stamped"]]
        print(json.dumps({"ok": not bad, "bad": bad}))
        return 0 if not bad else 1
    if len(argv) >= 4 and argv[1] == "repairs":
        policy = read_json(argv[3])["definitions"]["Repair"]["const"]
        for vector in read_json(argv[2])["repairs"]:
            if repair(vector["trigger"], vector["applied"], vector["disk"], policy) != vector["restored"]:
                print(json.dumps({"ok": False, "vector": vector["name"]}))
                return 1
        print(json.dumps({"ok": True}))
        return 0
    if len(argv) >= 4 and argv[1] == "compare":
        report = compare(argv[2], argv[3], argv[4:])
        print(json.dumps(report))
        return 0 if report["ok"] else 1
    sys.stderr.write(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
